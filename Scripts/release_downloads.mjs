#!/usr/bin/env node
// Puts the download links on top of a release's notes, and every package
// into its SHA256SUMS.txt.
//
//   node Scripts/release_downloads.mjs <tag> [--dry-run]
//
// The Mac and iPhone apps join a release after it is published, so CI runs
// this when it creates the release and again as they arrive
// (.github/workflows/builds.yml and website-links.yml). It rewrites only its
// own part of the notes, between the two "downloads" comments.
//
// Once a release is signed (SHA256SUMS.txt.sig, see docs/RELEASING.md) the
// checksums are left as they are: changing them would break the signature.
//
// Needs the gh command, signed in or with GH_TOKEN.
import { execFileSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const START = "<!-- downloads -->";
const END = "<!-- /downloads -->";
const SUMS = "SHA256SUMS.txt";
const SIG = "SHA256SUMS.txt.sig";

// Each system, and its files in the order they are offered.
const SYSTEMS = [
  ["Windows 10 and 11", [[/-x64\.msi$/, "Installer (.msi)"], [/-windows-x64-msi\.zip$/, "the same as .zip"]]],
  ["Mac (macOS 11 or newer)", [[/-macos\.dmg$/, "Disk image (.dmg)"], [/-macos-dmg\.zip$/, "the same as .zip"]]],
  ["Linux (64-bit)", [[/\.AppImage$/, "AppImage"], [/\.deb$/, "Debian and Ubuntu (.deb)"]]],
  ["Android 8 or newer", [[/-android\.apk$/, "App (.apk)"], [/-wear-os\.apk$/, "Wear OS watch (.apk)"]]],
  ["iPhone and iPad", [[/\.ipa$/, "Unsigned .ipa, to sideload"]]],
  ["Chrome, Edge, Firefox", [[/-browser-extension\.zip$/, "Send to Dolisty extension (.zip)"]]],
];

const size = (bytes) => (bytes < 1e6 ? `${Math.max(1, Math.round(bytes / 1e3))} KB` : `${(bytes / 1e6).toFixed(1)} MB`);

/** The part of the notes with the links, for these release files. */
export function downloads(assets, repo) {
  const rows = [];
  for (const [system, kinds] of SYSTEMS) {
    const links = kinds.flatMap(([re, label]) => {
      const a = assets.find((x) => re.test(x.name));
      return a ? [`[${label}](${a.browser_download_url}) (${size(a.size)})`] : [];
    });
    if (links.length) rows.push(`| **${system}** | ${links.join(" · ")} |`);
  }
  rows.push("| **Any browser** | [dolisty.app/app](https://dolisty.app/app/), nothing to install |");
  const link = (name) => assets.find((a) => a.name === name)?.browser_download_url;
  let check = "";
  if (link(SUMS)) {
    check = `\n\nChecksums: [${SUMS}](${link(SUMS)})`;
    if (link(SIG)) check += `, [signed](${link(SIG)})`;
    check += ` · [how to check a download](https://github.com/${repo}/blob/master/docs/RELEASING.md#checking-a-download)`;
  }
  return `${START}\n## Downloads\n\n| | |\n|---|---|\n${rows.join("\n")}${check}\n${END}`;
}

/** The notes with that part on top, in place of an earlier one. */
export function withDownloads(body, part) {
  const text = (body || "").replaceAll("\r\n", "\n");
  const from = text.indexOf(START);
  const to = text.indexOf(END);
  const rest = from >= 0 && to > from ? text.slice(0, from) + text.slice(to + END.length) : text;
  return `${part}\n\n${rest.trim()}\n`;
}

/** SHA256SUMS.txt with a line for each of `files` ({name: sha256}), by name. */
export function sums(old, files) {
  const lines = new Map();
  for (const l of old.split(/\r?\n/)) {
    const m = l.match(/^([0-9a-f]{64}) [ *](.+)$/);
    if (m) lines.set(m[2], m[1]);
  }
  for (const [name, hash] of Object.entries(files)) lines.set(name, hash);
  return [...lines].sort(([a], [b]) => (a < b ? -1 : 1)).map(([n, h]) => `${h}  ${n}\n`).join("");
}

function main() {
  const tag = process.argv[2];
  const dry = process.argv.includes("--dry-run");
  if (!tag || tag.startsWith("-")) throw new Error("usage: node Scripts/release_downloads.mjs <tag> [--dry-run]");
  const repo = process.env.GITHUB_REPOSITORY || "iairu/dolisty";
  const gh = (...args) => execFileSync("gh", args, { maxBuffer: 1 << 30 });
  const read = () => JSON.parse(gh("api", `repos/${repo}/releases/tags/${tag}`));
  const fetchAsset = (a) => gh("api", "-H", "Accept: application/octet-stream", `repos/${repo}/releases/assets/${a.id}`);
  const work = mkdtempSync(join(tmpdir(), "dolisty-release-"));
  try {
    let release = read();
    const has = (name) => release.assets.find((a) => a.name === name);
    if (has(SIG)) {
      console.log(`${tag} is signed: ${SUMS} stays as it is`);
    } else {
      const old = has(SUMS) ? fetchAsset(has(SUMS)).toString("utf8") : "";
      const files = {};
      for (const a of release.assets) {
        if (a.name === SUMS) continue;
        // GitHub keeps each file's checksum; older releases have none.
        files[a.name] = a.digest?.startsWith("sha256:")
          ? a.digest.slice(7)
          : createHash("sha256").update(fetchAsset(a)).digest("hex");
      }
      const text = sums(old, files);
      if (text === old) console.log(`${SUMS} lists every file`);
      else if (dry) console.log(text);
      else {
        writeFileSync(join(work, SUMS), text);
        gh("release", "upload", tag, join(work, SUMS), "--clobber", "--repo", repo);
        console.log(`${SUMS}: ${text.split("\n").length - 1} files`);
        release = read();
      }
    }
    const body = withDownloads(release.body, downloads(release.assets, repo));
    if (dry) console.log(body);
    else if (body !== release.body) {
      writeFileSync(join(work, "body.json"), JSON.stringify({ body }));
      gh("api", "-X", "PATCH", `repos/${repo}/releases/${release.id}`, "--input", join(work, "body.json"), "--silent");
      console.log(`${tag}: download links updated`);
    }
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main();
