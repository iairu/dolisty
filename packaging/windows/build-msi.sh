#!/usr/bin/env bash
# Build the Dolisty Windows MSI and pack it into a zip.
#
# Runs on Linux (cross-compiling with mingw-w64 and packaging with wixl from
# msitools). Requirements:
#   rustup target add x86_64-pc-windows-gnu
#   apt install mingw-w64 wixl zip python3
#
# Usage: packaging/windows/build-msi.sh [--skip-build]
# Output: dist/Dolisty-<version>-x64.msi and dist/Dolisty-<version>-windows-x64-msi.zip
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/../.." && pwd)"
crate="$root/Native"
target="x86_64-pc-windows-gnu"
out="$root/dist"

version="$(sed -n 's/^version *= *"\(.*\)"/\1/p' "$crate/Cargo.toml" | head -n1)"
[ -n "$version" ] || { echo "could not read version from $crate/Cargo.toml" >&2; exit 1; }

if [ "${1:-}" != "--skip-build" ]; then
  # Static CRT/libgcc so the exe needs no MinGW DLLs beside it.
  RUSTFLAGS="${RUSTFLAGS:-} -C target-feature=+crt-static" \
    cargo build ${CARGO_BUILD_FLAGS:-} --manifest-path "$crate/Cargo.toml" --release --target "$target"
fi

exe="$crate/target/$target/release/dolisty.exe"
icon="$crate/packaging/icons/icon.ico"
[ -f "$exe" ] || { echo "missing $exe" >&2; exit 1; }
[ -f "$icon" ] || { echo "missing $icon" >&2; exit 1; }

mkdir -p "$out"
msi="$out/Dolisty-$version-x64.msi"
zip="$out/Dolisty-$version-windows-x64-msi.zip"
rm -f "$msi" "$zip"

# The wizard's license page reads License.rtf from the working directory.
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
python3 "$here/license-rtf.py" "$root/LICENSE" "$work/License.rtf"

# The stock wizard artwork is replaced by Dolisty's: wixl loads the dialog
# bitmaps from its extension directory, so use a copy with ours dropped in.
extsrc="$(ls -d /usr/share/wixl-*/ext | head -n1)"
[ -d "$extsrc/ui" ] || { echo "wixl UI extension not found under /usr/share/wixl-*/ext" >&2; exit 1; }
cp -r "$extsrc" "$work/ext"
cp "$here/bitmaps/dlgbmp.bmp" "$here/bitmaps/bannrbmp.bmp" "$work/ext/ui/bitmaps/"

(cd "$work" && wixl --arch x64 --extdir "$work/ext" --ext ui \
  -D Version="$version" -D ExePath="$exe" -D IconPath="$icon" \
  -o "$msi" "$here/dolisty.wxs")

(cd "$out" && sha256sum "$(basename "$msi")" > SHA256SUMS.txt \
  && zip -j -9 "$zip" "$(basename "$msi")" SHA256SUMS.txt "$here/INSTALL.txt")

echo "built $msi"
echo "built $zip"
