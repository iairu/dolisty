#!/usr/bin/env node
// Translates the hand-written pages of dolisty.app (home page, feature gaps, the open letters)
// into the 22 other languages of the app, the same way the docs are translated.
//
// English stays the source: website/index.html, website/feature-gaps.html and website/letters/*.html.
// This script cuts each page into translatable pieces (every run of text with its inline tags,
// plus alt, title, aria-label and the SEO meta tags), looks each piece up in
// website-i18n/<code>.json and writes the page again with the translations:
//   /          -> website/<lang>.html                (served at /de, /pt-br, /zh-cn ...)
//   /feature-gaps, /letters/<slug> -> website/<lang>/feature-gaps.html, website/<lang>/letters/<slug>.html
// A piece with no translation stays English. Numbers are placeholders ({0}, {1} ...), so a new
// version number or feature count does not undo a translation.
//
// Text that the pages' scripts write (the comparison matrix, the view captions, the download
// buttons) goes through window.T(), which this script defines in each translated page from the
// same files. In the English pages T() returns its argument.
//
// It also writes the language menu and the hreflang links into the English pages, and
// website-i18n/en.json: every piece in English, the list to translate.
//
// Run by Scripts/website_seo.mjs (after it rewrites the home page and the JSON-LD, before the
// sitemap), or alone:  node Scripts/website_i18n.mjs [--check]
import { readFileSync, writeFileSync, mkdirSync, existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const REPO_ROOT = join(dirname(fileURLToPath(import.meta.url)), "..");
const ROOT = join(REPO_ROOT, "website");
const TR_DIR = join(REPO_ROOT, "website-i18n");
const SITE = "https://dolisty.app";

// The languages of the app (Native/src/i18n.rs), English first. Same list as Scripts/website_docs.mjs.
export const LANGS = [
  ["en", "English", "en_US"], ["cs", "Čeština", "cs_CZ"], ["de", "Deutsch", "de_DE"], ["es", "Español", "es_ES"],
  ["fr", "Français", "fr_FR"], ["id", "Bahasa Indonesia", "id_ID"], ["it", "Italiano", "it_IT"], ["hu", "Magyar", "hu_HU"],
  ["nl", "Nederlands", "nl_NL"], ["pl", "Polski", "pl_PL"], ["pt-BR", "Português (Brasil)", "pt_BR"], ["ro", "Română", "ro_RO"],
  ["sk", "Slovenčina", "sk_SK"], ["sv", "Svenska", "sv_SE"], ["vi", "Tiếng Việt", "vi_VN"], ["tr", "Türkçe", "tr_TR"],
  ["ru", "Русский", "ru_RU"], ["uk", "Українська", "uk_UA"], ["hi", "हिन्दी", "hi_IN"], ["ja", "日本語", "ja_JP"],
  ["ko", "한국어", "ko_KR"], ["zh-CN", "简体中文", "zh_CN"], ["zh-TW", "繁體中文", "zh_TW"],
].map(([code, name, locale]) => ({ code, name, locale, slug: code.toLowerCase(), prefix: code === "en" ? "" : "/" + code.toLowerCase() }));

// The translated pages. `path` is the English URL; `js` lists the strings the page's script
// passes to T() besides literal T("...") calls.
const grabFrom = (src, re) => { const m = src.match(re); return m ? Function('"use strict";return (' + m[1] + ")")() : null; };
export const PAGES = [
  // "Version 1" stands for T("Version " + v), which writes the latest release's number.
  { file: "index.html", path: "/", js: (src) => [...(grabFrom(src, /var CMP = (\[[\s\S]*?\n  \]);/) || []).flatMap(([c, fs]) => [c, ...fs.flatMap(([n, , note]) => [n, note])]), "Version 1"] },
  { file: "feature-gaps.html", path: "/feature-gaps", js: (src) => [
    ...(grabFrom(src, /const D=(\[[\s\S]*?\n\]);/) || []).flatMap(([c, fs]) => [c, ...fs.flatMap(([n, , note]) => [n, note])]),
    ...Object.values(grabFrom(src, /const B=(\{[\s\S]*?\});\n/) || {}),
    "1 present, 1 partial",
  ] },
  { file: "letters/not-the-best.html", path: "/letters/not-the-best" },
  { file: "letters/take-our-code.html", path: "/letters/take-our-code" },
];
// Paths that have a translated version; links to them are pointed at the reader's language.
const LOCAL = /^\/(?:docs|feature-gaps|letters\/[\w-]+)(?=$|[/#?])/;
export const localPath = (u, L) => {
  if (!L.prefix || !u.startsWith("/") || u.startsWith("//")) return u;
  if (u === "/") return L.prefix;
  if (u.startsWith("/#") || u.startsWith("/?")) return L.prefix + u.slice(1);
  return LOCAL.test(u) ? L.prefix + u : u;
};
const localUrl = (u, L) => (u.startsWith(SITE + "/") ? SITE + localPath(u.slice(SITE.length), L) : u);

// ---------- normalizing a piece into its lookup key ----------
// Whitespace collapses, comments go, typographic entities become characters, a bare & becomes
// &amp;, and every number in the text (not inside tags) becomes {0}, {1} ...
const ENT = { "&rsquo;": "\u2019", "&lsquo;": "\u2018", "&ldquo;": "\u201C", "&rdquo;": "\u201D", "&mdash;": "\u2014", "&ndash;": "\u2013", "&hellip;": "\u2026", "&rarr;": "\u2192", "&middot;": "\u00B7", "&quot;": '"', "&#39;": "'", "&#039;": "'", "&apos;": "'" };
const NUM = /&#?\w+;|(\d+(?:[.,:]\d+)*)/g;
export function norm(s) {
  const nums = [];
  const key = String(s).replace(/<!--[\s\S]*?-->/g, "").replace(/\s+/g, " ").trim()
    .replace(/&(?![a-z][a-z0-9]*;|#\d+;|#x[0-9a-f]+;)/gi, "&amp;")
    .split(/(<[^>]*>)/).map((p, i) => i % 2 ? p : p
      .replace(/&#(\d+);/g, (m, d) => ([38, 60, 62].includes(+d) ? m : String.fromCodePoint(+d)))
      .replace(/&[a-z]+;|&#0?39;/g, (m) => ENT[m] || m)
      .replace(NUM, (m, d) => { if (!d) return m; nums.push(d); return `{${nums.length - 1}}`; }))
    .join("");
  return { key, nums };
}
const fillNums = (t, nums) => t.replace(/\{(\d+)\}/g, (m, i) => (i < nums.length ? nums[i] : m));
// The same lookup in the browser, for the strings the pages' scripts write.
const RUNTIME = `(function(){var D=window.I18N||{},E=${JSON.stringify(ENT)};function n(s){var m=[];var k=String(s).replace(/<!--[\\s\\S]*?-->/g,"").replace(/\\s+/g," ").trim().replace(/&(?![a-z][a-z0-9]*;|#\\d+;|#x[0-9a-f]+;)/gi,"&amp;").split(/(<[^>]*>)/).map(function(p,i){return i%2?p:p.replace(/&#(\\d+);/g,function(x,d){return d==38||d==60||d==62?x:String.fromCodePoint(+d)}).replace(/&[a-z]+;|&#0?39;/g,function(x){return E[x]||x}).replace(/&#?\\w+;|(\\d+(?:[.,:]\\d+)*)/g,function(x,d){if(!d)return x;m.push(d);return"{"+(m.length-1)+"}"})}).join("");return[k,m]}window.T=function(s){var r=n(s),v=D[r[0]];return v==null?s:v.replace(/\\{(\\d+)\\}/g,function(x,i){return i<r[1].length?r[1][i]:x})}})();`;

// ---------- a small HTML parser that keeps source offsets ----------
const VOID = new Set("area base br col embed hr img input link meta source track wbr".split(" "));
const RAW = new Set(["script", "style"]);
// Inline tags that stay inside a piece. <small> is left out on purpose: the notes under a
// feature name are their own piece, so the static table and the script share the same text.
const INLINE = new Set("a abbr b bdi bdo br cite code data del dfn em i ins kbd mark q s samp span strong sub sup time u wbr".split(" "));
// Never translated, never looked into for text (attributes still are, except under translate="no").
const SKIP = new Set("script style svg code kbd pre template noscript textarea".split(" "));
const TAG = /<([a-zA-Z][\w:-]*)((?:\s+[^\s"'>\/=]+(?:\s*=\s*(?:"[^"]*"|'[^']*'|[^\s"'>]+))?)*)\s*(\/?)>/y;
const ATTR = /([^\s"'>\/=]+)(?:\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s"'>]+)))?/dg;

export function parse(html) {
  const root = { t: "el", name: "#root", children: [], attrs: [], s: 0, e: html.length };
  const stack = [root];
  const top = () => stack[stack.length - 1];
  let i = 0;
  const text = (s, e) => { if (e > s) top().children.push({ t: "text", s, e, v: html.slice(s, e), parent: top() }); };
  while (i < html.length) {
    const lt = html.indexOf("<", i);
    if (lt < 0) { text(i, html.length); break; }
    text(i, lt);
    if (html.startsWith("<!--", lt)) { const e = html.indexOf("-->", lt) + 3; top().children.push({ t: "comment", s: lt, e, parent: top() }); i = e; continue; }
    if (html.startsWith("<!", lt) || html.startsWith("<?", lt)) { i = html.indexOf(">", lt) + 1; continue; }
    if (html[lt + 1] === "/") {
      const m = /<\/([a-zA-Z][\w:-]*)\s*>/y; m.lastIndex = lt;
      const r = m.exec(html);
      if (!r) { text(lt, lt + 1); i = lt + 1; continue; }
      const name = r[1].toLowerCase();
      const k = stack.map((x) => x.name).lastIndexOf(name);
      if (k > 0) { while (stack.length > k + 1) { const x = stack.pop(); x.ce = x.e = lt; } const x = stack.pop(); x.ce = lt; x.e = lt + r[0].length; }
      i = lt + r[0].length; continue;
    }
    TAG.lastIndex = lt;
    const m = TAG.exec(html);
    if (!m) { text(lt, lt + 1); i = lt + 1; continue; }
    const name = m[1].toLowerCase();
    const el = { t: "el", name, s: lt, oe: lt + m[0].length, attrs: [], children: [], parent: top() };
    const aStart = lt + 1 + m[1].length;
    ATTR.lastIndex = 0;
    for (let a; (a = ATTR.exec(m[2])); ) {
      const g = a[2] != null ? 2 : a[3] != null ? 3 : a[4] != null ? 4 : 0;
      el.attrs.push({ name: a[1].toLowerCase(), value: g ? a[g] : "", vs: g ? aStart + a.indices[g][0] : -1, ve: g ? aStart + a.indices[g][1] : -1 });
    }
    top().children.push(el);
    i = el.oe;
    if (VOID.has(name) || m[3]) { el.e = el.ce = el.oe; continue; }
    if (RAW.has(name)) {
      const close = html.toLowerCase().indexOf(`</${name}`, el.oe);
      const end = close < 0 ? html.length : close;
      el.children.push({ t: "text", s: el.oe, e: end, v: html.slice(el.oe, end), parent: el, raw: true });
      el.ce = end; el.e = close < 0 ? end : html.indexOf(">", close) + 1; i = el.e; continue;
    }
    stack.push(el);
  }
  while (stack.length > 1) { const x = stack.pop(); x.ce = x.e = html.length; }
  return root;
}
const attr = (el, n) => (el.attrs.find((a) => a.name === n) || {}).value;
const noTranslate = (el) => { for (let x = el; x; x = x.parent) if (x.t === "el" && attr(x, "translate") === "no") return true; return false; };
const isInline = (n) => n.t !== "el" || (INLINE.has(n.name) && attr(n, "translate") !== "no" && n.children.every(isInline));
const plain = (s) => s.replace(/<[^>]+>/g, "").replace(/&[#\w]+;/g, " ").replace(/\s+/g, " ").trim();
// Pieces that are names, not words.
const KEEP = new Set(["Tick Tick", "Dolisty", "dolisty", "GitHub", "Todoist", "TickTick", "MS To Do", "Things 3", "Any.do", "OneNote", "Google Tasks", "Apple Reminders", "Notion", "Evernote", "Windows", "Linux", "macOS", "Android", "AppImage", "Ctrl", "Alt", "Space", "LVL"]);
// "Todoist: Has it" (a cell of the comparison) is the app's name and a translated label.
const APP_LABEL = /^(Dolisty|Todoist|TickTick|MS To Do|Things 3|Any\.do|OneNote|Google Tasks|Apple Reminders|Notion|Evernote): (Has it|Partly|Partial|Missing)$/;
const wanted = (s) => { const p = plain(s); return /\p{L}{2,}/u.test(p) && !KEEP.has(p) && !/^LVL \d+$/.test(p); };

const TR_ATTRS = ["alt", "title", "aria-label", "placeholder"];
const TR_META = new Set(["description", "og:title", "og:description", "og:image:alt", "twitter:title", "twitter:description", "twitter:image:alt"]);

// Every translatable piece of a page: [start, end, kind] with kind "html" (inner HTML) or "attr".
export function pieces(html) {
  const out = [];
  const tree = parse(html);
  const unit = (run) => {
    let a = 0, b = run.length - 1;
    const blank = (n) => n.t === "comment" || (n.t === "text" && !/\S/.test(n.v));
    while (a <= b && blank(run[a])) a++;
    while (b >= a && blank(run[b])) b--;
    if (a > b) return;
    let s = run[a].s, e = run[b].e;
    while (/\s/.test(html[s])) s++;
    while (/\s/.test(html[e - 1])) e--;
    if (wanted(html.slice(s, e))) out.push([s, e, "html"]);
  };
  const walk = (el) => {
    if (el.name !== "#root" && (SKIP.has(el.name) || attr(el, "translate") === "no")) return;
    let run = [];
    const flush = () => {
      // Punctuation between two tags (", ") does not make a piece; words do.
      if (run.some((n) => n.t === "text" && /[\p{L}\p{N}]/u.test(n.v))) unit(run);
      else run.forEach((n) => n.t === "el" && walk(n));
      run = [];
    };
    for (const c of el.children) {
      if (isInline(c)) run.push(c);
      else { flush(); walk(c); }
    }
    flush();
  };
  walk(tree);
  const attrs = (el) => {
    if (el.t !== "el" || RAW.has(el.name) || attr(el, "translate") === "no") return;
    for (const a of el.attrs) {
      if (a.vs < 0) continue;
      const meta = el.name === "meta" && a.name === "content" && TR_META.has(attr(el, "name") || attr(el, "property"));
      if ((TR_ATTRS.includes(a.name) || meta) && wanted(a.value)) out.push([a.vs, a.ve, "attr"]);
    }
    el.children.forEach(attrs);
  };
  attrs(tree);
  return out.sort((x, y) => x[0] - y[0]);
}

// Strings in T("...") calls of the page's inline scripts.
const tCalls = (html) => [...html.matchAll(/\bT\("((?:[^"\\]|\\.)*)"\)/g)].map((m) => JSON.parse(`"${m[1]}"`));

// ---------- JSON-LD ----------
const LD_TEXT = new Set(["name", "headline", "description", "alternativeHeadline", "articleSection", "text"]);
const LD_LOCAL = new Set(["WebPage", "Article", "BreadcrumbList", "ListItem", "FAQPage", "Question", "Answer"]);
const LD_KEEP = new Set(["Organization", "WebSite", "VideoObject", "SoftwareSourceCode"]);
const decode = (s) => s.replace(/&amp;/g, "&").replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&quot;/g, '"');
function walkLd(node, fn, type) {
  if (Array.isArray(node)) return node.map((x) => walkLd(x, fn, type));
  if (!node || typeof node !== "object") return node;
  const t = node["@type"] || type;
  const o = {};
  for (const [k, v] of Object.entries(node)) {
    if (typeof v === "string") o[k] = fn(k, v, t);
    else if (k === "featureList" && Array.isArray(v)) o[k] = v.map((x) => fn("name", x, t));
    else o[k] = walkLd(v, fn, t);
  }
  return o;
}
const ldTexts = (k, v, t) => LD_TEXT.has(k) && !LD_KEEP.has(t) ? (k === "text" ? [...v.matchAll(/<p>([\s\S]*?)<\/p>/g)].map((m) => m[1]) : [v]) : [];

// ---------- the language menu ----------
const ICON_LANG = `<svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true"><path d="M12 21a9 9 0 100-18 9 9 0 000 18zM3.6 9h16.8M3.6 15h16.8M12 3c2.3 2.5 3.5 5.5 3.5 9s-1.2 6.5-3.5 9c-2.3-2.5-3.5-5.5-3.5-9s1.2-6.5 3.5-9z" fill="none" stroke="currentColor" stroke-width="1.6"/></svg>`;
const escA = (s) => String(s).replace(/&/g, "&amp;").replace(/"/g, "&quot;").replace(/</g, "&lt;");
const docsLabel = (L) => { try { return JSON.parse(readFileSync(join(REPO_ROOT, "docs", "i18n", L.code + ".json"), "utf8")).language || "Language"; } catch { return "Language"; } };
const langMenu = (page, L, live) => `<details class="lang" translate="no"><summary aria-label="${escA(docsLabel(L))}">${ICON_LANG}<span>${L.name}</span></summary><div class="lang__menu"><p class="lang__title">${escA(docsLabel(L))}</p><ul>${live.map((l) => `<li><a href="${localPath(page.path, l)}" hreflang="${l.code}" lang="${l.code}"${l === L ? ' aria-current="true"' : ""}>${l.name}</a></li>`).join("")}</ul></div></details><script>(function(){var d=document.currentScript.previousElementSibling;document.addEventListener("click",function(e){if(d.open&&!d.contains(e.target))d.open=false});document.addEventListener("keydown",function(e){if(e.key==="Escape"&&d.open){d.open=false;d.querySelector("summary").focus()}})})();</script>`;

const loadTr = (L) => {
  const f = join(TR_DIR, L.code + ".json");
  if (!existsSync(f)) return null;
  const raw = JSON.parse(readFileSync(f, "utf8"));
  const m = new Map();
  for (const [k, v] of Object.entries(raw)) if (typeof v === "string" && v.trim()) m.set(k, v);
  return m;
};

// ---------- build ----------
export function build({ quiet = false, only = null } = {}) {
  const sources = PAGES.map((p) => ({ ...p, src: readFileSync(join(ROOT, p.file), "utf8") }));
  const live = LANGS.filter((L) => L.code === "en" || existsSync(join(TR_DIR, L.code + ".json")));

  // 1. The English pages: language menu, hreflang and og:locale:alternate (idempotent).
  const head = (src, page, L) => {
    src = src.replace(/<html lang="[^"]*"/, `<html lang="${L.code}"`);
    src = src.replace(/\n<link rel="alternate" hreflang="[^"]*" href="[^"]*">/g, "").replace(/\n<meta property="og:locale:alternate" content="[^"]*">/g, "");
    const url = SITE + localPath(page.path, L);
    src = src.replace(/<link rel="canonical" href="[^"]*">/, `<link rel="canonical" href="${url}">` + live.map((l) => `\n<link rel="alternate" hreflang="${l.code}" href="${SITE}${localPath(page.path, l)}">`).join("") + `\n<link rel="alternate" hreflang="x-default" href="${SITE}${page.path}">`);
    src = src.replace(/<meta property="og:url" content="[^"]*">/, `<meta property="og:url" content="${url}">`);
    src = src.replace(/<meta property="og:locale" content="[^"]*">/, `<meta property="og:locale" content="${L.locale}">` + live.filter((l) => l !== L).map((l) => `\n<meta property="og:locale:alternate" content="${l.locale}">`).join(""));
    return src.replace(/<!--LANG-->[\s\S]*?<!--\/LANG-->/g, `<!--LANG-->${langMenu(page, L, live)}<!--/LANG-->`);
  };
  const EN = LANGS[0];
  for (const p of sources) {
    if (!p.src.includes("<!--LANG-->")) throw new Error(`${p.file}: no <!--LANG--><!--/LANG--> marker for the language menu`);
    const next = head(p.src, p, EN);
    if (next !== p.src) { writeFileSync(join(ROOT, p.file), next); p.src = next; }
  }

  // 2. The list to translate.
  const catalog = new Map(); // key -> first English text
  const add = (s) => { const { key } = norm(s); if (key && /\p{L}{2,}/u.test(plain(key)) && !catalog.has(key)) catalog.set(key, key); };
  for (const p of sources) {
    p.pieces = pieces(p.src);
    for (const [s, e] of p.pieces) { const t = p.src.slice(s, e), m = t.match(APP_LABEL); add(m ? m[2] : t); }
    p.jsStrings = [...new Set([...tCalls(p.src), ...(p.js ? p.js(p.src) : [])].filter((x) => x && /\p{L}{2,}/u.test(x)))];
    p.jsStrings.forEach(add);
    const ld = p.src.match(/<script type="application\/ld\+json">([\s\S]*?)<\/script>/);
    if (ld) walkLd(JSON.parse(ld[1]), (k, v, t) => { ldTexts(k, v, t).forEach(add); return v; });
  }
  mkdirSync(TR_DIR, { recursive: true });
  writeFileSync(join(TR_DIR, "en.json"), JSON.stringify(Object.fromEntries(catalog), null, 2) + "\n");

  // 3. Every other language.
  const report = [];
  for (const L of LANGS.slice(1)) {
    if (only && only !== L.code) continue;
    const tr = loadTr(L);
    if (!tr) continue;
    let missing = 0;
    const missed = new Set();
    const look = (s) => {
      const app = s.match(APP_LABEL);
      if (app) { const v = look(app[2]); return v == null ? null : `${app[1]}: ${v}`; }
      const { key, nums } = norm(s);
      const v = tr.get(key);
      if (v == null) { if (catalog.has(key) && !missed.has(key)) { missed.add(key); missing++; } return null; }
      return fillNums(v, nums);
    };
    for (const p of sources) {
      let out = "", at = 0;
      for (const [s, e, kind] of p.pieces) {
        if (s < at) continue;
        const v = look(p.src.slice(s, e));
        out += p.src.slice(at, s) + (v == null ? p.src.slice(s, e) : kind === "attr" ? v.replace(/"/g, "&quot;") : v);
        at = e;
      }
      out += p.src.slice(at);
      // Links to translated pages stay in this language.
      out = out.replace(/(\shref=")([^"]*)"/g, (m, a, u) => a + localPath(u, L) + '"');
      out = head(out, p, L);
      // JSON-LD: translated names and descriptions, this page's URLs.
      out = out.replace(/(<script type="application\/ld\+json">)([\s\S]*?)(<\/script>)/, (m, a, json, b) => {
        const ld = walkLd(JSON.parse(json), (k, v, t) => {
          if (k === "inLanguage" && t !== "VideoObject") return L.code;
          if ((k === "url" || k === "@id" || k === "item") && LD_LOCAL.has(t)) return localUrl(v, L);
          if (!LD_TEXT.has(k) || LD_KEEP.has(t)) return v;
          if (k === "text") return v.replace(/<p>([\s\S]*?)<\/p>/g, (x, inner) => `<p>${look(inner) ?? inner}</p>`).replace(/href=\\?"([^"\\]*)\\?"/g, (x, u) => `href="${localPath(u, L)}"`);
          const r = look(v);
          return r == null ? v : decode(r.replace(/<[^>]+>/g, ""));
        });
        return a + JSON.stringify(ld).replace(/</g, "\\u003c") + b;
      });
      // The strings the page's scripts write.
      const dict = {};
      for (const s of p.jsStrings) { const { key } = norm(s); if (tr.has(key)) dict[key] = tr.get(key); }
      out = out.replace("</head>", `<script>window.I18N=${JSON.stringify(dict).replace(/</g, "\\u003c")};${RUNTIME}</script>\n</head>`);
      const dest = p.path === "/" ? join(ROOT, L.slug + ".html") : join(ROOT, L.slug, p.file);
      mkdirSync(dirname(dest), { recursive: true });
      writeFileSync(dest, out);
    }
    report.push([L.code, catalog.size - missing, catalog.size]);
  }
  if (!quiet) for (const [c, n, t] of report) console.log(`${n === t ? "ok" : "partial"}: ${c} ${n}/${t} strings`);
  return { live, catalog, report };
}

// Translated pages, for the sitemap: [{ path, file, lang }]
export const translatedPages = () => LANGS.slice(1).filter((L) => existsSync(join(TR_DIR, L.code + ".json")))
  .flatMap((L) => PAGES.map((p) => ({ path: localPath(p.path, L), file: p.path === "/" ? L.slug + ".html" : `${L.slug}/${p.file}`, lang: L.code })));

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const only = process.argv.slice(2).find((a) => !a.startsWith("--"));
  const { report } = build({ only });
  if (process.argv.includes("--check") && report.some(([, n, t]) => n !== t)) process.exit(1);
}
