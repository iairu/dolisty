#!/usr/bin/env bash
# Packs the "Send to Dolisty" browser extension (Extension/) into one zip
# that Chrome, Edge, Brave and Firefox all take, with the app's version.
#
#   Scripts/package_extension.sh                 -> Extension/dist/Dolisty-<version>-browser-extension.zip
#   Scripts/package_extension.sh 0.6.4 out/      -> out/Dolisty-0.6.4-browser-extension.zip
#
# The release (.github/workflows/builds.yml) adds the zip to each release.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
version="${1:-$("$root/Scripts/version.sh")}"
out="${2:-$root/Extension/dist}"
mkdir -p "$out"
out="$(cd "$out" && pwd)"
if ! [[ $version =~ ^[0-9]+(\.[0-9]+){0,3}$ ]]; then
  echo "Browser extensions need a version of up to four numbers, not \"$version\"" >&2
  exit 1
fi

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
cd "$root/Extension"
cp -R manifest.json background.js send.js popup.html popup.js options.html options.js style.css icons "$work/"
sed -i.bak "s/\"version\": \"[^\"]*\"/\"version\": \"$version\"/" "$work/manifest.json"
rm -f "$work/manifest.json.bak"
zip_file="$out/Dolisty-$version-browser-extension.zip"
rm -f "$zip_file"
(cd "$work" && zip -qr -X "$zip_file" .)
echo "$zip_file"
