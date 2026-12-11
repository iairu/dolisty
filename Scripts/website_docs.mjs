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
// Writes website/docs.html, website/docs/**/*.html and website/docs/search-index.json.
// Run `node Scripts/website_seo.mjs` afterwards: it adds the pages to sitemap.xml.
//   node Scripts/website_docs.mjs
import { readFileSync, writeFileSync, mkdirSync, existsSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";
import { sections } from "../docs/nav.mjs";

const REPO_ROOT = join(dirname(fileURLToPath(import.meta.url)), "..");
const SRC = join(REPO_ROOT, "docs", "en");
const SITE_DIR = join(REPO_ROOT, "website");
const SITE = "https://dolisty.app";
const REPO = "https://github.com/iairu/dolisty";
const ISSUES = `${REPO}/issues/new/choose`;

const esc = (s) => String(s).replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
const strip = (s) => s.replace(/<\/?(p|li|td|th|tr|h[1-6]|div|pre|ul|ol|dd|dt|summary|figcaption|br)\b[^>]*>/gi, " ").replace(/<[^>]+>/g, "").replace(/&nbsp;/g, " ").replace(/&amp;/g, "&").replace(/&lt;/g, "<").replace(/&gt;/g, ">").replace(/&quot;/g, '"').replace(/&#39;/g, "'").replace(/\s+/g, " ").trim();
const slugify = (s) => strip(s).toLowerCase().normalize("NFKD").replace(/[\u0300-\u036f]/g, "").replace(/[^a-z0-9]+/g, "-").replace(/^-+|-+$/g, "").slice(0, 60);

const OS = { windows: "Windows", mac: "macOS", linux: "Linux", android: "Android", ios: "iPhone and iPad", web: "Web app" };

// ---------- sources ----------
function readPage(file) {
  const raw = readFileSync(file, "utf8");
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

// The pages in reading order.
const all = [];
const homePage = { ...readPage(join(SRC, "index.html")), path: "/docs", file: "docs.html", src: "docs/en/index.html", section: null };
for (const s of sections) {
  const idx = { ...readPage(join(SRC, `${s.slug}.html`)), path: `/docs/${s.slug}`, file: `docs/${s.slug}.html`, src: `docs/en/${s.slug}.html`, section: s, isIndex: true };
  s.index = idx;
  s.items = [idx];
  all.push(idx);
  for (const p of s.pages) {
    const page = { ...readPage(join(SRC, s.slug, `${p}.html`)), path: `/docs/${s.slug}/${p}`, file: `docs/${s.slug}/${p}.html`, src: `docs/en/${s.slug}/${p}.html`, section: s };
    s.items.push(page);
    all.push(page);
  }
  s.title = idx.nav || idx.title;
}
const byPath = new Map([[homePage.path, homePage], ...all.map((p) => [p.path, p])]);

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
const images = new Set();

// ---------- transforms ----------
function transform(page) {
  let html = page.body;
  const toc = [];
  const used = new Set();
  // Heading ids and the table of contents.
  html = html.replace(/<h([23])((?:\s[^>]*)?)>([\s\S]*?)<\/h\1>/g, (all, lvl, attrs, inner) => {
    let id = (attrs.match(/\sid="([^"]+)"/) || [])[1];
    if (!id) { id = slugify(inner) || "section"; let n = 2; const base = id; while (used.has(id)) id = `${base}-${n++}`; attrs += ` id="${id}"`; }
    used.add(id);
    toc.push({ id, level: +lvl, text: strip(inner) });
    return `<h${lvl}${attrs}><a class="anchor" href="#${id}" aria-hidden="true" tabindex="-1">#</a>${inner}</h${lvl}>`;
  });
  // Platform selectors.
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
<div class="os-tabs__bar" role="tablist" aria-label="Platform">${panels.map((p, i) => `<button type="button" role="tab" id="${id}-t${i}" aria-controls="${id}-p${i}" aria-selected="${i === 0}" data-os="${p.ks.join(" ")}">${esc(p.label)}</button>`).join("")}</div>
${panels.map((p, i) => `<div class="os-tabs__panel" role="tabpanel" id="${id}-p${i}" aria-labelledby="${id}-t${i}" data-os="${p.ks.join(" ")}"><p class="os-tabs__label">${esc(p.label)}</p>\n${p.body.trim()}\n</div>`).join("\n")}
</div>`;
  });
  if (html.includes('<div class="os">') || html.includes("<!-- /panel -->")) {
    throw new Error(`${page.src}: a platform selector was not closed with <!-- /os --> and <!-- /panel -->`);
  }
  // Images.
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
  // Internal links must point at pages that exist.
  html.replace(/href="(\/docs[^"#]*)(#[^"]*)?"/g, (m, p) => {
    if (!byPath.has(p)) throw new Error(`${page.src}: link to a missing page ${p}`);
    return m;
  });
  const faq = [];
  html.replace(/<details class="faq">\s*<summary>([\s\S]*?)<\/summary>([\s\S]*?)<\/details>/g, (m, q, a) => { faq.push([strip(q), strip(a)]); return m; });
  return { html, toc, faq };
}

// ---------- git dates ----------
const git = (args) => { try { return execSync(`git ${args}`, { cwd: REPO_ROOT, stdio: ["ignore", "pipe", "ignore"] }).toString().trim(); } catch { return ""; } };
const today = new Date().toISOString().slice(0, 10);
const dirty = new Set(git("status --porcelain -- docs").split("\n").filter(Boolean).map((l) => l.slice(3)));
const modified = (src) => dirty.has(src) || [...dirty].some((d) => d.endsWith("/") && src.startsWith(d)) ? today : (git(`log -1 --format=%cs -- ${src}`) || today);
const published = (src) => git(`log --diff-filter=A --format=%cs -- ${src}`).split("\n").pop() || today;

// ---------- layout ----------
const MARK = `<svg width="0" height="0" style="position:absolute" aria-hidden="true" focusable="false"><defs><mask id="gap" maskUnits="userSpaceOnUse" x="0" y="0" width="120" height="120"><rect width="120" height="120" fill="#fff"/><path d="M64 66 L98 4.8" stroke="#000" stroke-width="23"/></mask><symbol id="mark" viewBox="0 0 120 120"><circle cx="56" cy="70" r="34" fill="none" stroke="var(--red)" stroke-width="12" mask="url(#gap)"/><path d="M40 63 L54 84 L94 12" fill="none" stroke="var(--red)" stroke-width="12" stroke-linecap="round" stroke-linejoin="round"/></symbol></defs></svg>`;
const ICON_SEARCH = `<svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true"><path d="M21 21l-5.2-5.2M17 10.5a6.5 6.5 0 11-13 0 6.5 6.5 0 0113 0z" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"/></svg>`;

const ldTag = (o) => `<script type="application/ld+json">${JSON.stringify(o).replace(/</g, "\\u003c")}</script>`;

function head(page, { title, desc, ld }) {
  const url = SITE + page.path;
  return `<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${esc(title)}</title>
<meta name="description" content="${esc(desc)}">
<meta name="robots" content="index, follow, max-image-preview:large, max-snippet:-1">
<meta name="color-scheme" content="light dark">
<meta name="theme-color" content="#E8321F">
<link rel="canonical" href="${url}">
<link rel="alternate" hreflang="en" href="${url}">
<link rel="alternate" hreflang="x-default" href="${url}">
<link rel="icon" href="/assets/icon.svg" type="image/svg+xml">
<link rel="icon" href="/favicon.ico" sizes="48x48">
<link rel="apple-touch-icon" href="/assets/apple-touch-icon.png" sizes="180x180">
<meta property="og:type" content="article">
<meta property="og:site_name" content="Dolisty">
<meta property="og:locale" content="en_US">
<meta property="og:title" content="${esc(title)}">
<meta property="og:description" content="${esc(desc)}">
<meta property="og:url" content="${url}">
<meta property="og:image" content="${SITE}/assets/og/docs.png">
<meta property="og:image:type" content="image/png">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="Dolisty documentation: guides for every feature on Windows, Mac, Linux, Android, iPhone and the web.">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:title" content="${esc(title)}">
<meta name="twitter:description" content="${esc(desc)}">
<meta name="twitter:image" content="${SITE}/assets/og/docs.png">
<link rel="preload" href="/assets/fonts/bricolage-grotesque-latin.woff2" as="font" type="font/woff2" crossorigin>
<link rel="preload" href="/assets/fonts/instrument-sans-latin.woff2" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="/assets/fonts/fonts.css">
<link rel="stylesheet" href="/assets/docs.css">
<script>try{var o=localStorage.getItem("dolisty-docs-os");if(o)document.documentElement.dataset.os=o}catch(e){}</script>
${ld.map(ldTag).join("\n")}
</head>
<body>
${MARK}
<a class="skip" href="#content">Skip to content</a>
`;
}

const topbar = `<header class="top">
  <div class="top__in">
    <a class="lockup" href="/" aria-label="Dolisty home"><svg class="mark" aria-hidden="true"><use href="#mark"/></svg><span class="wm"><b>do</b>listy</span></a>
    <a class="top__docs" href="/docs">Docs</a>
    <button type="button" class="search-btn" data-search-open aria-label="Search the documentation">${ICON_SEARCH}<span>Search the docs</span><kbd>Ctrl K</kbd></button>
    <nav class="top__nav" aria-label="Site">
      <a href="/#features" class="opt">Features</a>
      <a href="/app/" class="opt">Web app</a>
      <a href="${REPO}" class="opt">GitHub</a>
      <a class="btn" href="/#download">Download</a>
    </nav>
    <button type="button" class="nav-btn" aria-expanded="false" aria-controls="docs-nav" aria-label="Documentation menu"><span></span><span></span><span></span></button>
  </div>
  <nav class="tabs" aria-label="Documentation sections">
    <div class="tabs__in">
      __TABS__
    </div>
  </nav>
</header>`;

const searchDialog = `<div class="search" id="search" hidden>
  <div class="search__backdrop" data-search-close></div>
  <div class="search__panel" role="dialog" aria-modal="true" aria-label="Search the documentation">
    <div class="search__field">${ICON_SEARCH}<input id="search-input" type="search" placeholder="Search the docs, e.g. repeat, sync, Dropbox" autocomplete="off" spellcheck="false" aria-controls="search-results" aria-label="Search"><kbd>Esc</kbd></div>
    <div class="search__results" id="search-results" role="listbox">
      <div class="search__empty">
        <p>Type to search every page, or jump to a section:</p>
        <div class="search__quick">__QUICK__</div>
      </div>
    </div>
  </div>
</div>`;

const footer = `<footer class="foot">
  <div class="foot__in">
    <a class="lockup" href="/" aria-label="Dolisty home"><svg class="mark" aria-hidden="true"><use href="#mark"/></svg><span class="wm"><b>do</b>listy</span></a>
    <span>Free and open source under the MIT license.</span>
    <nav aria-label="Footer">
      <a href="/docs">Docs</a>
      <a href="/docs/help">Get help</a>
      <a href="${ISSUES}">Submit feedback</a>
      <a href="${REPO}">GitHub</a>
      <a href="${REPO}/releases">Releases</a>
      <a href="/feature-gaps">Feature gaps</a>
      <a href="/trust">Privacy &amp; trust</a>
    </nav>
  </div>
</footer>
<script src="/assets/docs.js" defer></script>
</body>
</html>
`;

const tabs = (cur) => sections.map((s) => `<a href="/docs/${s.slug}"${cur === s ? ' aria-current="true"' : ""}>${esc(s.title)}</a>`).join("\n      ");
const quick = sections.map((s) => `<a href="/docs/${s.slug}">${esc(s.title)}</a>`).join("");
const badge = (p) => p.new ? `<span class="badge-new">New in ${esc(p.new)}</span>` : "";

function sidebar(page) {
  const out = [];
  out.push(`<a class="side__home${page === homePage ? " on" : ""}" href="/docs"${page === homePage ? ' aria-current="page"' : ""}>Documentation home</a>`);
  for (const s of sections) {
    const open = page.section === s;
    out.push(`<details class="side__sec"${open ? " open" : ""}><summary>${esc(s.title)}</summary><ul>${s.items.map((p) => `<li><a href="${p.path}"${p === page ? ' aria-current="page"' : ""}>${esc(p.isIndex ? "Overview" : p.nav || p.title)}${p.new ? ' <span class="dot-new" title="New">new</span>' : ""}</a></li>`).join("")}</ul></details>`);
  }
  return out.join("\n");
}

function render(page, idx) {
  const { html, toc, faq } = transform(page);
  const s = page.section;
  const prev = idx > 0 ? all[idx - 1] : page === homePage ? null : homePage;
  const next = page === homePage ? all[0] : all[idx + 1];
  const title = page === homePage ? (page.seo || page.title) : `${page.seo || page.title} · Dolisty Docs`;
  const crumbs = [["Dolisty", "/"], ["Docs", "/docs"]];
  if (s && !page.isIndex) crumbs.push([s.title, `/docs/${s.slug}`]);
  if (page !== homePage) crumbs.push([page.nav || page.title, page.path]);
  const url = SITE + page.path;
  const ld = [
    {
      "@context": "https://schema.org",
      "@type": page === homePage || page.isIndex ? "CollectionPage" : "TechArticle",
      "@id": url + "#page",
      url,
      name: page.title,
      headline: page.title,
      description: page.description,
      inLanguage: "en",
      datePublished: published(page.src),
      dateModified: modified(page.src),
      image: `${SITE}/assets/og/docs.png`,
      isPartOf: { "@type": "WebSite", "@id": `${SITE}/#website`, name: "Dolisty", url: SITE + "/" },
      about: { "@type": "SoftwareApplication", name: "Dolisty", applicationCategory: "ProductivityApplication", operatingSystem: "Windows, macOS, Linux, Android, iOS, Web", url: SITE + "/" },
      publisher: { "@type": "Organization", "@id": `${SITE}/#org`, name: "Dolisty", url: SITE + "/", logo: `${SITE}/assets/icon-512.png` },
      ...(page === homePage || page.isIndex ? {} : { author: { "@type": "Organization", "@id": `${SITE}/#org`, name: "Dolisty" } }),
    },
    { "@context": "https://schema.org", "@type": "BreadcrumbList", itemListElement: crumbs.map(([name, path], i) => ({ "@type": "ListItem", position: i + 1, name, item: SITE + path })) },
  ];
  if (faq.length) ld.push({ "@context": "https://schema.org", "@type": "FAQPage", mainEntity: faq.map(([q, a]) => ({ "@type": "Question", name: q, acceptedAnswer: { "@type": "Answer", text: a } })) });

  const children = page.isIndex ? s.items.slice(1) : page === homePage ? null : null;
  const cards = children ? `<div class="cards">${children.map((p) => `<a class="card" href="${p.path}"><b>${esc(p.title)}${badge(p)}</b><span>${esc(p.description)}</span></a>`).join("")}</div>` : "";

  const doc = head(page, { title, desc: page.description, ld }) +
    topbar.replace("__TABS__", tabs(s)) + `
<div class="docs">
  <aside class="side" id="docs-nav" aria-label="Documentation">
    <nav>
${sidebar(page)}
    </nav>
  </aside>
  <main class="content" id="content">
    <article>
      <nav class="crumbs" aria-label="Breadcrumb"><ol>${crumbs.map(([n, p], i) => i === crumbs.length - 1 ? `<li><span aria-current="page">${esc(n)}</span></li>` : `<li><a href="${p}">${esc(n)}</a></li>`).join("")}</ol></nav>
      <header class="doc-head">
        <h1>${esc(page.title)}</h1>${badge(page)}
        <p class="lede">${esc(page.description)}</p>
      </header>
      <div class="prose">
${html.trim()}
${cards}
      </div>
      <div class="doc-meta">
        <span>Updated ${modified(page.src)}</span>
        <a href="${REPO}/blob/master/${page.src}">Edit this page on GitHub</a>
        <a href="${ISSUES}">Something wrong or missing? Tell us</a>
      </div>
      <nav class="pager" aria-label="Previous and next page">
        ${prev ? `<a class="pager__prev" href="${prev.path}" rel="prev"><span>Previous</span><b>${esc(prev.nav || prev.title)}</b></a>` : "<span></span>"}
        ${next ? `<a class="pager__next" href="${next.path}" rel="next"><span>Next</span><b>${esc(next.nav || next.title)}</b></a>` : "<span></span>"}
      </nav>
    </article>
  </main>
  <aside class="toc" aria-label="On this page">
    ${toc.length ? `<p class="toc__title">On this page</p>
    <nav><ul>${toc.map((t) => `<li class="l${t.level}"><a href="#${t.id}">${esc(t.text)}</a></li>`).join("")}</ul></nav>` : ""}
  </aside>
</div>
${searchDialog.replace("__QUICK__", quick)}
${footer}`;
  return { doc, toc, html };
}

// ---------- write ----------
rmSync(join(SITE_DIR, "docs"), { recursive: true, force: true });
const index = [];
const pages = [homePage, ...all];
pages.forEach((page) => {
  const i = all.indexOf(page);
  const { doc, toc, html } = render(page, i);
  const out = join(SITE_DIR, page.file);
  mkdirSync(dirname(out), { recursive: true });
  writeFileSync(out, doc);
  const title = page.seo || page.title;
  if (title.length > 50) console.warn(`warn: long title (${title.length + 15}) ${page.path}`);
  if (page.description.length > 158 || page.description.length < 70) console.warn(`warn: description is ${page.description.length} characters: ${page.path}`);
  index.push({
    t: page.title,
    u: page.path,
    s: page.section ? page.section.title : "Docs",
    d: page.description,
    h: toc.map((t) => [t.text, t.id]),
    x: strip(html.replace(/<p class="os-tabs__label">[\s\S]*?<\/p>/g, "")).slice(0, 6000),
  });
});
writeFileSync(join(SITE_DIR, "docs", "search-index.json"), JSON.stringify(index));
console.log(`ok: ${pages.length} docs pages, ${images.size} images, ${sections.length} sections`);
