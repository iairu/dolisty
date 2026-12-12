#!/usr/bin/env node
// Builds the documentation at dolisty.app/docs from the sources in docs/.
//
//   docs/nav.mjs                 the sections and the order of their pages
//   docs/en/index.html           the docs home (served at /docs)
//   docs/en/<section>.html       a section's overview (/docs/<section>)
//   docs/en/<section>/<page>.html  a page (/docs/<section>/<page>)
//
// Each source starts with a front matter comment:
//   <!--
//   title: Quick add           the page's h1
//   nav: Quick add             shorter label for the sidebar (optional)
//   seo: Quick add syntax ...  the <title> (optional, defaults to the title)
//   description: ...           the meta description and the lede under the h1
//   new: 0.5.7                 shows a "New in 0.5.7" badge (optional)
//   -->
// and is plain HTML after it, with a few extras the script expands:
//   <h2>/<h3> get ids from their text (unless they have one) and fill "On this page".
//   <div class="os"> holding <div data-os="windows,linux" data-label="Windows and Linux">
//     panels becomes a platform selector. Keys: windows, mac, linux, android, ios, web.
//     The visitor's choice is remembered and applies to every selector on every page.
//   <img src="/assets/docs/x.webp"> gets its width and height, lazy loading and async decoding.
//   <details class="faq"><summary>Q</summary>A</details> is also written as FAQPage JSON-LD.
//
// Translations live in docs/<lang>/ with the same files and the same heading structure,
// and docs/i18n/<lang>.json holds the strings of the page frame (header, sidebar, footer).
// English is served at /docs, every other language at /<lang>/docs (pt-br, zh-cn, zh-tw in
// lower case). Headings get the English ids by position, so #anchors work in every language.
// A page missing in a language falls back to the English text, marked noindex.
//
// Writes website/docs.html, website/docs/**, website/<lang>/docs.html, website/<lang>/docs/**
// and a search-index.json for each language.
// Run `node Scripts/website_seo.mjs` afterwards: it adds the pages to sitemap.xml.
//   node Scripts/website_docs.mjs
import { readFileSync, writeFileSync, mkdirSync, existsSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";
import { createHash } from "node:crypto";
import { sections } from "../docs/nav.mjs";

const REPO_ROOT = join(dirname(fileURLToPath(import.meta.url)), "..");
const DOCS = join(REPO_ROOT, "docs");
const SITE_DIR = join(REPO_ROOT, "website");
const SITE = "https://dolisty.app";
const REPO = "https://github.com/iairu/dolisty";
const ISSUES = `${REPO}/issues/new/choose`;

// The languages of the app (Native/src/i18n.rs), English first.
export const LANGS = [
  ["en", "English", "en_US"], ["cs", "Čeština", "cs_CZ"], ["de", "Deutsch", "de_DE"], ["es", "Español", "es_ES"],
  ["fr", "Français", "fr_FR"], ["id", "Bahasa Indonesia", "id_ID"], ["it", "Italiano", "it_IT"], ["hu", "Magyar", "hu_HU"],
  ["nl", "Nederlands", "nl_NL"], ["pl", "Polski", "pl_PL"], ["pt-BR", "Português (Brasil)", "pt_BR"], ["ro", "Română", "ro_RO"],
  ["sk", "Slovenčina", "sk_SK"], ["sv", "Svenska", "sv_SE"], ["vi", "Tiếng Việt", "vi_VN"], ["tr", "Türkçe", "tr_TR"],
  ["ru", "Русский", "ru_RU"], ["uk", "Українська", "uk_UA"], ["hi", "हिन्दी", "hi_IN"], ["ja", "日本語", "ja_JP"],
  ["ko", "한국어", "ko_KR"], ["zh-CN", "简体中文", "zh_CN"], ["zh-TW", "繁體中文", "zh_TW"],
].map(([code, name, locale]) => ({ code, name, locale, slug: code.toLowerCase(), base: code === "en" ? "/docs" : `/${code.toLowerCase()}/docs` }));

const esc = (s) => String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
const strip = (s) => s.replace(/<\/?(p|li|td|th|tr|h[1-6]|div|pre|ul|ol|dd|dt|summary|figcaption|br)\b[^>]*>/gi, " ").replace(/<[^>]+>/g, "").replace(/&nbsp;/g, " ").replace(/&amp;/g, "&").replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&quot;/g, '"').replace(/&#39;/g, "'").replace(/\s+/g, " ").trim();
const slugify = (s) => strip(s).toLowerCase().normalize("NFKD").replace(/[\u0300-\u036f]/g, "").replace(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "").slice(0, 60);
const OS_KEYS = ["windows", "mac", "linux", "android", "ios", "web"];
const fill = (s, o) => s.replace(/\{(\w+)\}/g, (m, k) => (k in o ? o[k] : m));

// The strings of the page frame, in English (docs/i18n/en.json). docs/i18n/<lang>.json
// translates them; a missing key stays English.
const EN = JSON.parse(readFileSync(join(DOCS, "i18n", "en.json"), "utf8"));

function readPage(file) {
  const raw = readFileSync(file, "utf8").replace(/^\uFEFF/, "").replace(/\r\n/g, "\n");
  const m = raw.match(/^<!--\n([\s\S]*?)\n-->\n?/);
  if (!m) throw new Error(`${file}: no front matter`);
  const meta = {};
  for (const line of m[1].split("\n")) {
    const i = line.indexOf(":");
    if (i > 0) meta[line.slice(0, i).trim()] = line.slice(i + 1).trim();
  }
  if (!meta.title || !meta.description) throw new Error(`${file}: title and description are required`);
  return { ...meta, body: raw.slice(m[0].length) };
}

// ---------- images ----------
const images = new Set();
// ---------- images ----------
function imageSize(path) {
  const b = readFileSync(path);
  if (b.toString("ascii", 1, 4) === "PNG") return [b.readUInt32BE(16), b.readUInt32BE(20)];
  if (b.toString("ascii", 0, 4) === "RIFF" && b.toString("ascii", 8, 12) === "WEBP") {
    const kind = b.toString("ascii", 12, 16);
    if (kind === "VP8X") return [1 + b.readUIntLE(24, 3), 1 + b.readUIntLE(27, 3)];
    if (kind === "VP8L") { const v = b.readUInt32LE(21); return [1 + (v & 0x3fff), 1 + ((v >> 14) & 0x3fff)]; }
    if (kind === "VP8 ") return [b.readUInt16LE(26) & 0x3fff, b.readUInt16LE(28) & 0x3fff];
  }
  if (b[0] === 0xff && b[1] === 0xd8) {
    let i = 2;
    while (i < b.length) {
      const marker = b[i + 1], len = b.readUInt16BE(i + 2);
      if (marker >= 0xc0 && marker <= 0xc3) return [b.readUInt16BE(i + 7), b.readUInt16BE(i + 5)];
      i += 2 + len;
    }
  }
  throw new Error(`unknown image format: ${path}`);
}

// ---------- git dates ----------
const git = (args) => { try { return execSync(`git ${args}`, { cwd: REPO_ROOT, stdio: ["ignore", "pipe", "ignore"] }).toString().trim(); } catch { return ""; } };
const today = new Date().toISOString().slice(0, 10);
const dirty = git("status --porcelain -- docs").split("\n").filter(Boolean).map((l) => l.slice(3));
const modified = (src) => dirty.some((d) => d === src || (d.endsWith("/") && src.startsWith(d))) ? today : (git(`log -1 --format=%cs -- ${src}`) || today);
const published = (src) => git(`log --diff-filter=A --format=%cs -- ${src}`).split("\n").pop() || today;

// ---------- the English structure ----------
// Every language follows the English pages: same order, same files, same heading ids.
const headingIds = (body) => {
  const ids = [], used = new Set();
  body.replace(/<h([23])((?:\s[^>]*)?)>([\s\S]*?)<\/h\1>/g, (m, lvl, attrs, inner) => {
    let id = (attrs.match(/\sid="([^"]+)"/) || [])[1];
    if (!id) { id = slugify(inner) || "section"; let n = 2; const base = id; while (used.has(id)) id = `${base}-${n++}`; }
    used.add(id); ids.push(id); return m;
  });
  return ids;
};
const STRUCT = [{ key: "index", rel: "", file: "index.html" }];
for (const s of sections) {
  STRUCT.push({ key: s.slug, rel: `/${s.slug}`, file: `${s.slug}.html`, section: s.slug, isIndex: true });
  for (const p of s.pages) STRUCT.push({ key: `${s.slug}/${p}`, rel: `/${s.slug}/${p}`, file: `${s.slug}/${p}.html`, section: s.slug });
}
const ENG = new Map(STRUCT.map((e) => { const pg = readPage(join(DOCS, "en", e.file)); return [e.key, { ...pg, ids: headingIds(pg.body) }]; }));
const RELS = new Set(STRUCT.map((e) => e.rel));

// Content hashes of the docs stylesheet and script, so browsers fetch a new copy after a change
// (vercel.json caches /assets for a week).
const ASSET_V = Object.fromEntries(["css", "js"].map((x) => [x, createHash("sha1").update(readFileSync(join(SITE_DIR, "assets", `docs.${x}`))).digest("hex").slice(0, 10)]));

// Languages that have docs.
const LIVE = LANGS.filter((l) => l.code === "en" || existsSync(join(DOCS, l.code)));

// ---------- layout ----------
const MARK = `<svg width="0" height="0" style="position:absolute" aria-hidden="true" focusable="false"><defs><mask id="gap" maskUnits="userSpaceOnUse" x="0" y="0" width="120" height="120"><rect width="120" height="120" fill="#fff"/><path d="M64 66 L98 4.8" stroke="#000" stroke-width="23"/></mask><symbol id="mark" viewBox="0 0 120 120"><circle cx="56" cy="70" r="34" fill="none" stroke="var(--red)" stroke-width="12" mask="url(#gap)"/><path d="M40 63 L54 84 L94 12" fill="none" stroke="var(--red)" stroke-width="12" stroke-linecap="round" stroke-linejoin="round"/></symbol></defs></svg>`;
const ICON_SEARCH = `<svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true"><path d="M21 21l-5.2-5.2M17 10.5a6.5 6.5 0 11-13 0 6.5 6.5 0 0113 0z" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/></svg>`;
const ICON_LANG = `<svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true"><path d="M12 21a9 9 0 100-18 9 9 0 000 18zM3.6 9h16.8M3.6 15h16.8M12 3c2.3 2.5 3.5 5.5 3.5 9s-1.2 6.5-3.5 9c-2.3-2.5-3.5-5.5-3.5-9s1.2-6.5 3.5-9z" fill="none" stroke="currentColor" stroke-width="1.6"/></svg>`;
const ldTag = (o) => `<script type="application/ld+json">${JSON.stringify(o).replace(/</g, "\\u003c")}</script>`;

function build(L) {
  const T = { ...EN, ...(L.code === "en" ? {} : JSON.parse(existsSync(join(DOCS, "i18n", `${L.code}.json`)) ? readFileSync(join(DOCS, "i18n", `${L.code}.json`), "utf8") : "{}")) };
  const OS = Object.fromEntries(OS_KEYS.map((k) => [k, T[`os_${k}`]]));
  const local = (href) => L.code === "en" ? href : href.replace(/^\/docs(?=$|[/#?])/, L.base);
  const warns = [];

  // Pages, in reading order.
  const pages = STRUCT.map((e) => {
    const en = ENG.get(e.key);
    const file = join(DOCS, L.code, e.file);
    let pg = en, translated = L.code === "en";
    if (!translated && existsSync(file)) { pg = readPage(file); translated = true; }
    else if (!translated) warns.push(`missing ${L.code}/${e.file}`);
    return { ...pg, key: e.key, path: L.base + e.rel, file: (L.code === "en" ? "" : L.slug + "/") + (e.rel ? `docs${e.rel}.html` : "docs.html"), src: translated ? `docs/${L.code}/${e.file}` : `docs/en/${e.file}`, enIds: en.ids, sectionSlug: e.section, isIndex: !!e.isIndex, isHome: e.key === "index", translated };
  });
  const home = pages[0];
  const secs = sections.map((s) => {
    const items = pages.filter((p) => p.sectionSlug === s.slug);
    const sec = { slug: s.slug, index: items[0], items, title: items[0].nav || items[0].title };
    items.forEach((p) => (p.section = sec));
    return sec;
  });
  const flat = pages.slice(1);

  function transform(page) {
    let html = page.body;
    const toc = [];
    const used = new Set();
    let n = 0;
    const count = (html.match(/<h([23])(?:\s[^>]*)?>[\s\S]*?<\/h\1>/g) || []).length;
    if (page.translated && L.code !== "en" && count !== page.enIds.length) warns.push(`${page.src}: ${count} headings, English has ${page.enIds.length}; anchors may differ`);
    html = html.replace(/<h([23])((?:\s[^>]*)?)>([\s\S]*?)<\/h\1>/g, (all, lvl, attrs, inner) => {
      let id = (attrs.match(/\sid="([^"]+)"/) || [])[1];
      if (!id) {
        id = (count === page.enIds.length && page.enIds[n]) || slugify(inner) || "section";
        let k = 2; const base = id; while (used.has(id)) id = `${base}-${k++}`;
        attrs += ` id="${id}"`;
      }
      n++;
      used.add(id);
      toc.push({ id, level: +lvl, text: strip(inner) });
      return `<h${lvl}${attrs}><a class="anchor" href="#${id}" aria-hidden="true" tabindex="-1">#</a>${inner}</h${lvl}>`;
    });
    let group = 0;
    html = html.replace(/<div class="os">([\s\S]*?)<\/div>\s*<!-- \/os -->/g, (all, inner) => {
      group++;
      const panels = [];
      inner.replace(/<div data-os="([^"]+)"(?: data-label="([^"]+)")?>([\s\S]*?)<\/div>\s*<!-- \/panel -->/g, (m, keys, label, body) => {
        const ks = keys.split(",").map((k) => k.trim());
        ks.forEach((k) => { if (!OS[k]) throw new Error(`${page.src}: unknown platform ${k}`); });
        panels.push({ ks, label: label || ks.map((k) => OS[k]).join(", "), body });
        return "";
      });
      if (!panels.length) throw new Error(`${page.src}: empty platform selector`);
      const id = `os${group}`;
      return `<div class="os-tabs" data-os-group>
<div class="os-tabs__bar" role="tablist" aria-label="${esc(T.platform)}">${panels.map((p, i) => `<button type="button" role="tab" id="${id}-t${i}" aria-controls="${id}-p${i}" aria-selected="${i === 0}" data-os="${p.ks.join(" ")}">${esc(p.label)}</button>`).join("")}</div>
${panels.map((p, i) => `<div class="os-tabs__panel" role="tabpanel" id="${id}-p${i}" aria-labelledby="${id}-t${i}" data-os="${p.ks.join(" ")}"><p class="os-tabs__label">${esc(p.label)}</p>\n${p.body.trim()}\n</div>`).join("\n")}
</div>`;
    });
    if (html.includes('<div class="os">') || html.includes("<!-- /panel -->")) throw new Error(`${page.src}: a platform selector was not closed with <!-- /os --> and <!-- /panel -->`);
    html = html.replace(/<img\s([^>]*?)\/?>/g, (all, attrs) => {
      const src = (attrs.match(/src="([^"]+)"/) || [])[1];
      if (!src || !src.startsWith("/")) return all;
      const file = join(SITE_DIR, src);
      if (!existsSync(file)) throw new Error(`${page.src}: missing image ${src}`);
      images.add(src);
      if (!/\salt="/.test(" " + attrs)) throw new Error(`${page.src}: image without alt: ${src}`);
      const [w, h] = imageSize(file);
      let a = attrs.trim();
      if (!/width=/.test(a)) a += ` width="${w}" height="${h}"`;
      if (!/loading=/.test(a)) a += ` loading="lazy" decoding="async"`;
      return `<img ${a}>`;
    });
    html = html.replace(/href="\/docs([^"#]*)(#[^"]*)?"/g, (m, rel, hash = "") => {
      if (!RELS.has(rel)) throw new Error(`${page.src}: link to a missing page /docs${rel}`);
      return `href="${L.base}${rel}${hash}"`;
    });
    const faq = [];
    html.replace(/<details class="faq">\s*<summary>([\s\S]*?)<\/summary>([\s\S]*?)<\/details>/g, (m, q, a) => { faq.push([strip(q), strip(a)]); return m; });
    return { html, toc, faq };
  }

  const alternates = (key) => {
    const e = STRUCT.find((x) => x.key === key);
    const have = LANGS.filter((l) => l.code === "en" || existsSync(join(DOCS, l.code, e.file)));
    return have.map((l) => `<link rel="alternate" hreflang="${l.code}" href="${SITE}${l.base}${e.rel}">`).join("\n") + `\n<link rel="alternate" hreflang="x-default" href="${SITE}/docs${e.rel}">`;
  };
  const rel = (page) => STRUCT.find((e) => e.key === page.key).rel;
  // Links to the rest of the site go to its translation when there is one (Scripts/website_i18n.mjs).
  const siteHome = L.code !== "en" && existsSync(join(REPO_ROOT, "website-i18n", L.code + ".json")) ? "/" + L.slug : "";
  const site = (u) => (!siteHome ? u : u === "/" ? siteHome : u.startsWith("/#") ? siteHome + u.slice(1) : siteHome + u);
  const langMenu = (page, where) => `<details class="lang lang--${where}"><summary aria-label="${esc(T.language)}">${ICON_LANG}<span>${esc(L.name)}</span></summary><div class="lang__menu"><p class="lang__title">${esc(T.language)}</p><ul>${LIVE.map((l) => `<li><a href="${l.base}${rel(page)}" hreflang="${l.code}" lang="${l.code}"${l === L ? ' aria-current="true"' : ""}>${esc(l.name)}</a></li>`).join("")}</ul></div></details>`;

  function head(page, { title, desc, ld }) {
    const url = SITE + page.path;
    const robots = page.translated ? "index, follow, max-image-preview:large, max-snippet:-1" : "noindex, follow";
    return `<!DOCTYPE html>
<html lang="${L.code}" data-docs="${L.base}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${esc(title)}</title>
<meta name="description" content="${esc(desc)}">
<meta name="robots" content="${robots}">
<meta name="color-scheme" content="light dark">
<meta name="theme-color" content="#E8321F">
<link rel="canonical" href="${url}">
${page.translated ? alternates(page.key) : ""}
<link rel="icon" href="/assets/icon.svg" type="image/svg+xml">
<link rel="icon" href="/favicon.ico" sizes="48x48">
<link rel="apple-touch-icon" href="/assets/apple-touch-icon.png" sizes="180x180">
<meta property="og:type" content="article">
<meta property="og:site_name" content="Dolisty">
<meta property="og:locale" content="${L.locale}">
${LIVE.filter((l) => l !== L).map((l) => `<meta property="og:locale:alternate" content="${l.locale}">`).join("\n")}
<meta property="og:title" content="${esc(title)}">
<meta property="og:description" content="${esc(desc)}">
<meta property="og:url" content="${url}">
<meta property="og:image" content="${SITE}/assets/og/docs.png">
<meta property="og:image:type" content="image/png">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="${esc(T.ogAlt)}">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:title" content="${esc(title)}">
<meta name="twitter:description" content="${esc(desc)}">
<meta name="twitter:image" content="${SITE}/assets/og/docs.png">
<link rel="preload" href="/assets/fonts/bricolage-grotesque-latin.woff2" as="font" type="font/woff2" crossorigin>
<link rel="preload" href="/assets/fonts/instrument-sans-latin.woff2" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="/assets/fonts/fonts.css">
<link rel="stylesheet" href="/assets/docs.css?v=${ASSET_V.css}">
<script>try{var o=localStorage.getItem("dolisty-docs-os");if(o)document.documentElement.dataset.os=o}catch(e){}</script>
${ld.map(ldTag).join("\n")}
</head>
<body>
${MARK}
<a class="skip" href="#content">${esc(T.skip)}</a>
`;
  }

  const topbar = (page, cur) => `<header class="top">
  <div class="top__in">
    <a class="lockup" href="${site("/")}" aria-label="Dolisty"><svg class="mark" aria-hidden="true"><use href="#mark"/></svg><span class="wm"><b>do</b>listy</span></a>
    <a class="top__docs" href="${L.base}">${esc(T.docs)}</a>
    <button type="button" class="search-btn" data-search-open aria-label="${esc(T.searchLabel)}">${ICON_SEARCH}<span>${esc(T.searchButton)}</span><kbd>Ctrl K</kbd></button>
    <nav class="top__nav" aria-label="Site">
      <a href="${site("/#features")}" class="opt">${esc(T.features)}</a>
      <a href="/app/" class="opt">${esc(T.webApp)}</a>
      <a href="${REPO}" class="opt">GitHub</a>
      ${langMenu(page, "top")}
      <a class="btn" href="${site("/#download")}">${esc(T.download)}</a>
    </nav>
    <button type="button" class="nav-btn" aria-expanded="false" aria-controls="docs-nav" aria-label="${esc(T.menu)}"><span></span><span></span><span></span></button>
  </div>
  <nav class="tabs" aria-label="${esc(T.sections)}">
    <div class="tabs__in">
      ${secs.map((s) => `<a href="${s.index.path}"${cur === s ? ' aria-current="true"' : ""}>${esc(s.title)}</a>`).join("\n      ")}
    </div>
  </nav>
</header>`;

  const searchDialog = `<div class="search" id="search" hidden data-none="${esc(fill(T.searchNone, { issues: ISSUES }))}">
  <div class="search__backdrop" data-search-close></div>
  <div class="search__panel" role="dialog" aria-modal="true" aria-label="${esc(T.searchLabel)}">
    <div class="search__field">${ICON_SEARCH}<input id="search-input" type="search" placeholder="${esc(T.searchPlaceholder)}" autocomplete="off" spellcheck="false" aria-controls="search-results" aria-label="${esc(T.searchLabel)}"><kbd>Esc</kbd></div>
    <div class="search__results" id="search-results" role="listbox">
      <div class="search__empty">
        <p>${esc(T.searchHint)}</p>
        <div class="search__quick">${secs.map((s) => `<a href="${s.index.path}">${esc(s.title)}</a>`).join("")}</div>
      </div>
    </div>
  </div>
</div>`;

  const footer = (page) => `<footer class="foot">
  <div class="foot__in">
    <a class="lockup" href="${site("/")}" aria-label="Dolisty"><svg class="mark" aria-hidden="true"><use href="#mark"/></svg><span class="wm"><b>do</b>listy</span></a>
    <span>${esc(T.license)}</span>
    <nav aria-label="Footer">
      <a href="${L.base}">${esc(T.docs)}</a>
      <a href="${L.base}/help">${esc(T.getHelp)}</a>
      <a href="${ISSUES}">${esc(T.feedback)}</a>
      <a href="${REPO}">GitHub</a>
      <a href="${REPO}/releases">${esc(T.releases)}</a>
      <a href="${site("/feature-gaps")}">${esc(T.featureGaps)}</a>
      <a href="/trust">${esc(T.privacy)}</a>
    </nav>
    ${langMenu(page, "foot")}
  </div>
</footer>
<script src="/assets/docs.js?v=${ASSET_V.js}" defer></script>
</body>
</html>
`;

  const badge = (p) => p.new ? `<span class="badge-new">${esc(fill(T.newIn, { v: p.new }))}</span>` : "";
  // The sidebar lists only the pages of the section chosen in the tabs above it (on the docs
  // home, the first section), since the tabs already list the sections.
  const sidebar = (page) => {
    const s = page.section || secs[0];
    return [
      `<a class="side__home${page.isHome ? " on" : ""}" href="${L.base}"${page.isHome ? ' aria-current="page"' : ""}>${esc(T.docsHome)}</a>`,
      `<p class="side__title">${esc(s.title)}</p>`,
      `<ul class="side__list">${s.items.map((p) => `<li><a href="${p.path}"${p === page ? ' aria-current="page"' : ""}>${esc(p.isIndex ? T.overview : p.nav || p.title)}${p.new ? ` <span class="dot-new" title="${esc(T.newDot)}">${esc(T.newDot)}</span>` : ""}</a></li>`).join("")}</ul>`,
    ].join("\n");
  };

  function render(page) {
    const { html, toc, faq } = transform(page);
    const s = page.section;
    const i = flat.indexOf(page);
    const prev = page.isHome ? null : i > 0 ? flat[i - 1] : home;
    const next = page.isHome ? flat[0] : flat[i + 1];
    const title = page.isHome ? (page.seo || page.title) : `${page.seo || page.title} · ${T.titleSuffix}`;
    const crumbs = [["Dolisty", "/"], [T.docs, L.base]];
    if (s && !page.isIndex) crumbs.push([s.title, s.index.path]);
    if (!page.isHome) crumbs.push([page.nav || page.title, page.path]);
    const url = SITE + page.path;
    const ld = [
      {
        "@context": "https://schema.org",
        "@type": page.isHome || page.isIndex ? "CollectionPage" : "TechArticle",
        "@id": url + "#page", url, name: page.title, headline: page.title, description: page.description,
        inLanguage: page.translated ? L.code : "en",
        datePublished: published(page.src), dateModified: modified(page.src),
        image: `${SITE}/assets/og/docs.png`,
        isPartOf: { "@type": "WebSite", "@id": `${SITE}/#website`, name: "Dolisty", url: SITE + "/" },
        about: { "@type": "SoftwareApplication", name: "Dolisty", applicationCategory: "ProductivityApplication", operatingSystem: "Windows, macOS, Linux, Android, iOS, Web", url: SITE + "/" },
        publisher: { "@type": "Organization", "@id": `${SITE}/#org`, name: "Dolisty", url: SITE + "/", logo: `${SITE}/assets/icon-512.png` },
        ...(page.isHome || page.isIndex ? {} : { author: { "@type": "Organization", "@id": `${SITE}/#org`, name: "Dolisty" } }),
        ...(L.code !== "en" && page.translated ? { translationOfWork: { "@id": `${SITE}/docs${rel(page)}#page` } } : {}),
      },
      { "@context": "https://schema.org", "@type": "BreadcrumbList", itemListElement: crumbs.map(([name, path], k) => ({ "@type": "ListItem", position: k + 1, name, item: SITE + path })) },
    ];
    if (faq.length) ld.push({ "@context": "https://schema.org", "@type": "FAQPage", mainEntity: faq.map(([q, a]) => ({ "@type": "Question", name: q, acceptedAnswer: { "@type": "Answer", text: a } })) });
    const cards = page.isIndex ? `<div class="cards">${s.items.slice(1).map((p) => `<a class="card" href="${p.path}"><b>${esc(p.title)}${badge(p)}</b><span>${esc(p.description)}</span></a>`).join("")}</div>` : "";
    const doc = head(page, { title, desc: page.description, ld }) + topbar(page, s) + `
<div class="docs">
  <aside class="side" id="docs-nav" aria-label="${esc(T.docs)}">
    <nav>
${sidebar(page)}
    </nav>
  </aside>
  <main class="content" id="content">
    <article${page.translated ? "" : ' lang="en"'}>
      <nav class="crumbs" aria-label="${esc(T.breadcrumb)}"><ol>${crumbs.map(([nm, p], k) => k === crumbs.length - 1 ? `<li><span aria-current="page">${esc(nm)}</span></li>` : `<li><a href="${p}">${esc(nm)}</a></li>`).join("")}</ol></nav>
      ${page.translated ? "" : `<div class="callout warn" lang="${L.code}"><p>${esc(T.notTranslated)}</p></div>`}
      <header class="doc-head">
        <h1>${esc(page.title)}</h1>${badge(page)}
        <p class="lede">${esc(page.description)}</p>
      </header>
      <div class="prose">
${html.trim()}
${cards}
      </div>
      <div class="doc-meta">
        <span>${esc(fill(T.updated, { date: modified(page.src) }))}</span>
        <a href="${REPO}/blob/develop/${page.src}">${esc(T.edit)}</a>
        <a href="${ISSUES}">${esc(T.wrong)}</a>
      </div>
      <nav class="pager" aria-label="${esc(T.pager)}">
        ${prev ? `<a class="pager__prev" href="${prev.path}" rel="prev"><span>${esc(T.previous)}</span><b>${esc(prev.nav || prev.title)}</b></a>` : "<span></span>"}
        ${next ? `<a class="pager__next" href="${next.path}" rel="next"><span>${esc(T.next)}</span><b>${esc(next.nav || next.title)}</b></a>` : "<span></span>"}
      </nav>
    </article>
  </main>
  <aside class="toc" aria-label="${esc(T.onThisPage)}">
    ${toc.length ? `<p class="toc__title">${esc(T.onThisPage)}</p>
    <nav><ul>${toc.map((t) => `<li class="l${t.level}"><a href="#${t.id}">${esc(t.text)}</a></li>`).join("")}</ul></nav>` : ""}
  </aside>
</div>
${searchDialog}
${footer(page)}`;
    return { doc, toc, html };
  }

  const outDir = join(SITE_DIR, L.code === "en" ? "" : L.slug);
  if (L.code !== "en") rmSync(outDir, { recursive: true, force: true });
  else rmSync(join(SITE_DIR, "docs"), { recursive: true, force: true });
  const index = [];
  for (const page of pages) {
    const { doc, toc, html } = render(page);
    const out = join(SITE_DIR, page.file);
    mkdirSync(dirname(out), { recursive: true });
    writeFileSync(out, doc);
    if (L.code === "en") {
      const t = page.seo || page.title;
      if (t.length > 50) warns.push(`long title (${t.length + 15}) ${page.path}`);
      if (page.description.length > 158 || page.description.length < 70) warns.push(`description is ${page.description.length} characters: ${page.path}`);
    } else if (page.translated && page.description.length > 200) warns.push(`long description (${page.description.length}) ${page.path}`);
    if (!page.translated) continue;
    index.push({ t: page.title, u: page.path, s: page.section ? page.section.title : T.docs, d: page.description, h: toc.map((t) => [t.text, t.id]), x: strip(html.replace(/<p class="os-tabs__label">[\s\S]*?<\/p>/g, "")).slice(0, 6000) });
  }
  writeFileSync(join(outDir, "docs", "search-index.json"), JSON.stringify(index));
  return { pages, warns, translated: pages.filter((p) => p.translated).length };
}

// ---------- write ----------
const only = process.argv.slice(2);
let total = 0;
for (const L of LANGS) {
  if (only.length && !only.includes(L.code)) continue;
  const hasAny = L.code === "en" || existsSync(join(DOCS, L.code));
  if (!hasAny) { rmSync(join(SITE_DIR, L.slug), { recursive: true, force: true }); continue; }
  const { pages, warns, translated } = build(L);
  total += pages.length;
  warns.forEach((w) => console.warn(`warn: ${w}`));
  console.log(`ok: ${L.code} ${translated}/${pages.length} pages`);
}
console.log(`ok: ${total} docs pages, ${images.size} images, ${sections.length} sections`);
