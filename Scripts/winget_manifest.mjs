#!/usr/bin/env node
// Writes the winget manifest of a release's Windows installer:
//
//   node Scripts/winget_manifest.mjs <Dolisty-x.y.z-x64.msi> <folder>
//
// into <folder>, as the three files winget-pkgs wants. The texts come from
// packaging/winget/; the version, the checksum and the MSI's product code
// from the MSI itself, read with msiinfo (apt install msitools).
// .github/workflows/winget.yml runs this and hands the result to winget.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { basename, dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const [msi, out] = process.argv.slice(2);
if (!msi || !out) {
  console.error("usage: node Scripts/winget_manifest.mjs <Dolisty-x.y.z-x64.msi> <folder>");
  process.exit(2);
}
const version = basename(msi).match(/^Dolisty-(\d+\.\d+\.\d+)-x64\.msi$/)?.[1];
if (!version) throw new Error(`not the name of a Dolisty installer: ${basename(msi)}`);

const table = execFileSync("msiinfo", ["export", msi, "Property"], { encoding: "utf8" });
const property = (name) => {
  const line = table.split(/\r?\n/).find((l) => l.startsWith(`${name}\t`));
  if (!line) throw new Error(`the MSI has no ${name}`);
  return line.slice(name.length + 1);
};
if (property("ProductVersion") !== version) throw new Error(`the MSI is version ${property("ProductVersion")}, its name says ${version}`);

const values = {
  VERSION: version,
  SHA256: createHash("sha256").update(readFileSync(msi)).digest("hex").toUpperCase(),
  PRODUCT_CODE: property("ProductCode"),
  UPGRADE_CODE: property("UpgradeCode"),
  DATE: process.env.RELEASE_DATE || new Date().toISOString().slice(0, 10),
};
const templates = join(dirname(fileURLToPath(import.meta.url)), "..", "packaging", "winget");
mkdirSync(out, { recursive: true });
for (const file of readdirSync(templates).filter((f) => f.endsWith(".yaml"))) {
  const text = readFileSync(join(templates, file), "utf8").replace(/@([A-Z0-9_]+)@/g, (_, k) => {
    if (!values[k]) throw new Error(`${file}: no value for @${k}@`);
    return values[k];
  });
  writeFileSync(join(out, file), text);
  console.log(join(out, file));
}
