#!/usr/bin/env node
// Checks Scripts/release_downloads.mjs without touching a release:
//   node Scripts/test_release_downloads.mjs
import assert from "node:assert/strict";
import { downloads, sums, withDownloads } from "./release_downloads.mjs";

const asset = (name, size = 14_314_496) => ({ name, size, browser_download_url: `https://example.com/${name}` });
const early = ["Dolisty-0.9.2-android.apk", "Dolisty-0.9.2-wear-os.apk", "Dolisty-0.9.2-x64.msi",
  "Dolisty-0.9.2-windows-x64-msi.zip", "dolisty_0.9.2_amd64.deb", "dolisty_0.9.2_x86_64.AppImage", "SHA256SUMS.txt"].map((n) => asset(n));

const first = downloads(early, "iairu/dolisty");
assert.match(first, /Windows.*\[Installer \(\.msi\)\]\(https:\/\/example\.com\/Dolisty-0\.9\.2-x64\.msi\) \(14\.3 MB\) · /);
assert.match(first, /Android.*-android\.apk.*-wear-os\.apk/);
assert.doesNotMatch(first, /Mac|iPhone|signed/);

const notes = "## What's new\r\n* A thing\r\n";
const once = withDownloads(notes, first);
assert.ok(once.startsWith("<!-- downloads -->") && once.endsWith("* A thing\n"));

// The Mac app arrives: the links change in place, the notes stay.
const second = downloads([...early, asset("Dolisty-0.9.2-macos.dmg"), asset("SHA256SUMS.txt.sig", 300)], "iairu/dolisty");
const twice = withDownloads(once, second);
assert.equal(twice.split("## Downloads").length, 2);
assert.equal(twice.split("## What's new").length, 2);
assert.match(twice, /Mac.*macos\.dmg/);
assert.match(twice, /\[signed\]/);
assert.equal(withDownloads(twice, second), twice);
assert.ok(withDownloads(null, first).includes("Downloads"));

const [a, b] = ["a".repeat(64), "b".repeat(64)];
assert.equal(sums(`${b}  z.msi\n`, { "a.dmg": a }), `${a}  a.dmg\n${b}  z.msi\n`);
assert.equal(sums(`${b}  z.msi\n`, { "z.msi": a }), `${a}  z.msi\n`);
assert.equal(sums("", {}), "");
console.log("release_downloads ok");
