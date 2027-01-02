#!/usr/bin/env node
// Renders the link preview images for dolisty.app and the GitHub social preview:
//   website/assets/og.png              home page (1200 x 630)
//   website/assets/og/<page>.png       one per subpage (1200 x 630), docs.png for all of /docs
//   _Assets/github-social-preview.png  for the repository's Settings → Social preview (1280 x 640)
// Uses the brand fonts and screenshots from website/assets. Needs Playwright with Chromium.
//   node Scripts/website_og.mjs
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import { dirname, join, extname, normalize } from "node:path";
import { fileURLToPath } from "node:url";

import { GUIDES } from "./website_guides.mjs";

const require = createRequire(import.meta.url);
const { chromium } = require("playwright");
const REPO_ROOT = join(dirname(fileURLToPath(import.meta.url)), "..");
const SITE = join(REPO_ROOT, "website");

// Scores come from the comparison data on the feature gaps page, like Scripts/website_seo.mjs.
const gaps = readFileSync(join(SITE, "feature-gaps.html"), "utf8");
const D = Function('"use strict";return (' + gaps.match(/const D=(\[[\s\S]*?\n\]);/)[1] + ")")();
const rows = D.flatMap(([, fs]) => fs.map(([, s]) => s));
const pct = (i) => Math.round((rows.reduce((a, s) => a + (s[i] === "y" ? 1 : s[i] === "p" ? 0.5 : 0), 0) / rows.length) * 100);

const MARK = `<svg viewBox="0 0 120 120" class="mark"><defs><mask id="g" maskUnits="userSpaceOnUse" x="0" y="0" width="120" height="120"><rect width="120" height="120" fill="#fff"/><path d="M64 66 L98 4.8" stroke="#000" stroke-width="23"/></mask></defs><circle cx="56" cy="70" r="34" fill="none" stroke="#E8321F" stroke-width="12" mask="url(#g)"/><path d="M40 63 L54 84 L94 12" fill="none" stroke="#E8321F" stroke-width="12" stroke-linecap="round" stroke-linejoin="round"/></svg>`;
const PLATFORMS = "Windows · Mac · Linux · Android · iPhone · Web";

const page = ({ w = 1200, h = 630, eyebrow = "", title, sub = "", shot = "", score = null, foot = PLATFORMS }) => `<!DOCTYPE html><html><head><meta charset="utf-8">
<link rel="stylesheet" href="/assets/fonts/fonts.css"><style>
*{box-sizing:border-box;margin:0}
html,body{width:${w}px;height:${h}px;overflow:hidden}
body{background:#fff;color:#1C1718;font-family:"Instrument Sans",sans-serif;position:relative}
body:before{content:"";position:absolute;inset:auto -120px -260px auto;width:760px;height:560px;background:radial-gradient(closest-side,rgba(232,50,31,.16),rgba(232,50,31,0));}
.l{position:absolute;left:72px;top:64px;bottom:60px;width:${shot ? 560 : w - 144}px;display:flex;flex-direction:column}
.brand{display:flex;align-items:center;gap:14px;font-family:"Bricolage Grotesque";font-size:40px;letter-spacing:-.02em}
.brand b{font-weight:800}.brand span{font-weight:400}
.mark{width:50px;height:50px;margin-top:-6px}
.eye{margin-top:auto;font-family:"JetBrains Mono",monospace;font-size:22px;color:#B8230F;letter-spacing:.01em}
h1{font-family:"Bricolage Grotesque";font-weight:800;font-size:${shot ? 64 : 76}px;line-height:1.0;letter-spacing:-.04em;margin-top:14px;text-wrap:balance}
h1 em{font-style:normal;color:#E8321F}
.sub{font-size:27px;line-height:1.35;color:#6B6163;margin-top:22px;max-width:${shot ? 540 : 900}px;text-wrap:pretty}
.foot{margin-top:auto;padding-top:24px;font-family:"JetBrains Mono",monospace;font-size:18px;color:#6B6163}
.shot{position:absolute;left:676px;top:110px;width:760px;border-radius:14px;box-shadow:0 2px 4px rgba(28,23,24,.08),0 30px 70px -18px rgba(28,23,24,.38);border:1px solid #E6E0E0}
.score{display:flex;gap:28px;margin-top:30px}
.score div{display:flex;flex-direction:column;padding:18px 26px;border-radius:16px;background:#F6F3F3;min-width:250px}
.score div.me{background:#E8321F;color:#fff}
.score b{font-family:"Bricolage Grotesque";font-size:64px;line-height:1;letter-spacing:-.03em}
.score span{font-size:21px;margin-top:6px;opacity:.85}
</style></head><body>
<div class="l"><div class="brand">${MARK}<span><b>do</b>listy</span></div>
${eyebrow ? `<div class="eye">${eyebrow}</div>` : '<div style="margin-top:auto"></div>'}
<h1>${title}</h1>${sub ? `<p class="sub">${sub}</p>` : ""}
${score ? `<div class="score"><div class="me"><b>${score[0]}%</b><span>Dolisty</span></div><div><b>${score[2]}%</b><span>${score[1]}</span></div></div>` : ""}
<div class="foot">${foot}</div></div>
${shot ? `<img class="shot" src="/assets/shots/${shot}-light.webp">` : ""}
</body></html>`;

const VS = [["todoist", "Todoist", 1], ["ticktick", "TickTick", 2], ["microsoft-to-do", "Microsoft To Do", 3], ["things-3", "Things 3", 4], ["any-do", "Any.do", 5], ["google-tasks", "Google Tasks", 7], ["apple-reminders", "Apple Reminders", 8], ["notion", "Notion", 9]];
const jobs = [
  ["website/assets/og.png", { title: "Finishing should<br><em>feel like something.</em>", sub: "A free, open-source to-do list app. Nested tasks, mind maps, board and calendar, habits and karma.", shot: "today" }],
  ["website/assets/og/app.png", { eyebrow: "dolisty.app/app", title: "Your to-do list,<br><em>in the browser.</em>", sub: "Works offline, no account. Tasks stay on your device.", shot: "board", foot: "Any browser · iPhone and Android included" }],
  ...VS.map(([slug, name, i]) => [`website/assets/og/vs-${slug}.png`, { eyebrow: `Dolisty vs ${name}`, title: `A free, open-source<br><em>${name} alternative.</em>`, score: [pct(0), name, pct(i)], foot: `${rows.length} features compared · ${PLATFORMS}` }]),
  ...GUIDES.map((g) => [`website/assets/og/guide-${g.slug}.png`, { eyebrow: g.og[0], title: g.og[1], sub: g.og[2], foot: "dolisty.app/guides" }]),
  ["website/assets/og/feature-gaps.png", { eyebrow: "Feature research", title: "How Dolisty compares with <em>ten to-do and notes apps.</em>", sub: "What it leads on, and what is still missing.", foot: "Todoist · TickTick · Things · Notion · Evernote and five more" }],
  ["website/assets/og/letter-not-the-best.png", { eyebrow: "An open letter to to-do app makers", title: "We don't want<br>to be <em>the best.</em>", sub: "We want people to own their lists and move freely between apps.", foot: "dolisty.app/letters" }],
  ["website/assets/og/letter-take-our-code.png", { eyebrow: "An open letter to app builders", title: "You're free to<br><em>take our code.</em>", sub: "Dolisty is MIT licensed. The quick-add parser, the sync, the mind map: no permission needed.", foot: "dolisty.app/letters" }],
  ["website/assets/og/trust.png", { eyebrow: "Privacy and trust", title: "Your tasks stay<br><em>on your devices.</em>", sub: "Our GDPR and CCPA notice, your rights, and an honest SOC 2 readiness report.", foot: "dolisty.app/trust" }],
  ["website/assets/og/docs.png", { eyebrow: "dolisty.app/docs", title: "Dolisty<br><em>documentation.</em>", sub: "Every feature, step by step, on Windows, Mac, Linux, Android, iPhone and the web.", shot: "today", foot: "Guides · Shortcuts · Sync · Integrations" }],
  ["website/assets/og/brand.png", { eyebrow: "Brand book", title: "Logo, colour,<br>type and <em>voice.</em>", sub: "Tick Red #E8321F, Bricolage Grotesque, Instrument Sans and JetBrains Mono.", foot: "dolisty.app/brand" }],
  ["_Assets/github-social-preview.png", { w: 1280, h: 640, title: "The free, open-source<br><em>to-do list app.</em>", sub: "Nested tasks, mind maps, board, calendar, habits and karma. No account.", shot: "today", foot: "github.com/iairu/dolisty · dolisty.app" }],
];

const TYPES = { ".css": "text/css", ".woff2": "font/woff2", ".webp": "image/webp", ".png": "image/png", ".svg": "image/svg+xml" };
let current = "";
const server = createServer((req, res) => {
  const url = decodeURIComponent(req.url.split("?")[0]);
  if (url === "/__og") { res.writeHead(200, { "content-type": "text/html" }); return res.end(current); }
  try { const p = normalize(join(SITE, url)); if (!p.startsWith(SITE)) throw 0; const b = readFileSync(p); res.writeHead(200, { "content-type": TYPES[extname(p)] || "application/octet-stream" }); res.end(b); }
  catch { res.writeHead(404); res.end(); }
}).listen(0);
const port = server.address().port;
const browser = await chromium.launch();
for (const [out, o] of jobs) {
  const w = o.w || 1200, h = o.h || 630;
  const p = await browser.newPage({ viewport: { width: w, height: h }, deviceScaleFactor: 1 });
  current = page(o);
  await p.goto(`http://127.0.0.1:${port}/__og`, { waitUntil: "networkidle" });
  await p.evaluate(() => document.fonts.ready);
  await p.screenshot({ path: join(REPO_ROOT, out), type: "png" });
  await p.close();
  console.log("wrote", out);
}
await browser.close();
server.close();
