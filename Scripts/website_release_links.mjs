#!/usr/bin/env node
// Points the download links written into dolisty.app's HTML at a GitHub release.
//
//   node Scripts/website_release_links.mjs [tag]
//
// With no tag it takes the newest published "dolisty-v*" release. Each
// ".../releases/download/<tag>/<file>" link in website/index.html is matched to
// the same kind of file (Windows .msi or .zip, AppImage, .deb, .apk, Mac .dmg or
// .zip, iPhone .ipa) in that release and rewritten; a kind the release lacks
// keeps its old link. The "Version x.y.z" texts on the page and in llms.txt
// follow. Run Scripts/website_seo.mjs afterwards for the JSON-LD and sitemap.
//
// CI runs this after every release (.github/workflows/builds.yml, "website" job).
// Set GITHUB_TOKEN or GH_TOKEN to avoid the API's anonymous rate limit.
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..", "website");
const REPO = process.env.GITHUB_REPOSITORY || "iairu/dolisty";
const KINDS = [
  ["msi", /\.msi$/i],
  ["win-zip", /windows.*\.zip$|msi.*\.zip$/i],
  ["appimage", /\.AppImage$/i],
  ["deb", /\.deb$/i],
  ["apk", /\.apk$/i],
  ["dmg", /mac.*\.dmg$/i],
  ["dmg-zip", /mac.*\.zip$/i],
  ["ipa", /\.ipa$/i],
];
const kindOf = (name) => (KINDS.find(([, re]) => re.test(name)) || [])[0];

async function api(path) {
  const token = process.env.GITHUB_TOKEN || process.env.GH_TOKEN;
  const headers = { Accept: "application/vnd.github+json", "User-Agent": "dolisty-website" };
  if (token) headers.Authorization = `Bearer ${token}`;
  const r = await fetch(`https://api.github.com/repos/${REPO}/${path}`, { headers });
  if (!r.ok) throw new Error(`GitHub API ${path}: ${r.status}`);
  return r.json();
}

const want = process.argv[2];
const rel = want
  ? await api(`releases/tags/${encodeURIComponent(want)}`)
  : (await api("releases?per_page=30")).find((r) => !r.draft && !r.prerelease && /^dolisty-v/.test(r.tag_name));
if (!rel) throw new Error("no dolisty-v release found");
// "dolisty-v0.5.5-613fbc9" -> "0.5.5"
const version = rel.tag_name.replace(/^dolisty-v/, "").replace(/-[0-9a-f]{7,40}$/i, "");
const assets = new Map();
for (const a of rel.assets) { const k = kindOf(a.name); if (k && !assets.has(k)) assets.set(k, a.browser_download_url); }
console.log(`${rel.tag_name} (version ${version}): ${[...assets.keys()].join(", ") || "no installers"}`);

const indexPath = join(ROOT, "index.html");
let html = readFileSync(indexPath, "utf8");
const kept = new Set();
html = html.replace(/https:\/\/github\.com\/[^/"]+\/[^/"]+\/releases\/download\/[^/"]+\/([^"<\s]+)/g, (url, file) => {
  const k = kindOf(file);
  if (k && assets.has(k)) return assets.get(k);
  kept.add(k || file);
  return url;
});
html = html.replace(/(<span id="hero-ver">)Version [^<]*(<\/span>)/, `$1Version ${version}$2`);
html = html.replace(/(<p class="ver" id="dl-ver">)Version [0-9][^ <]*/, `$1Version ${version}`);
writeFileSync(indexPath, html);

const llmsPath = join(ROOT, "llms.txt");
const month = new Date(rel.published_at).toLocaleDateString("en-US", { month: "long", year: "numeric", timeZone: "UTC" });
writeFileSync(llmsPath, readFileSync(llmsPath, "utf8").replace(/^- Version [^ ]+ \([^)]*\)/m, `- Version ${version} (${month})`));

if (kept.size) console.log(`kept older links for: ${[...kept].join(", ")} (not in ${rel.tag_name})`);
