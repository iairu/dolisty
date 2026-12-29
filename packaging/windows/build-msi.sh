#!/usr/bin/env bash
# Build the Dolisty Windows MSI and pack it into a zip.
#
# Runs on Linux (cross-compiling with mingw-w64 and packaging with wixl from
# msitools). Requirements:
#   rustup target add x86_64-pc-windows-gnu
#   apt install mingw-w64 wixl msitools zip python3
#   Rust 1.100 or older, unless mingw-w64's GNU ld is 2.44 or newer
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
  # Rust 1.101 and newer use native thread-local storage on windows-gnu;
  # linked by a GNU ld older than 2.44, dolisty.exe crashes as it starts on
  # Windows (access violation), though it runs under Wine.
  rust="$(cd "$crate" && rustc --version | cut -d' ' -f2)"
  ld="$(x86_64-w64-mingw32-ld --version | sed -n '1s/.* //p')"
  older() { [ "$1" != "$2" ] && [ "$(printf '%s\n' "$1" "$2" | sort -V | head -n1)" = "$1" ]; }
  if ! older "$rust" 1.101.0 && older "$ld" 2.44; then
    echo "Rust $rust with GNU ld $ld makes a dolisty.exe that crashes on Windows." >&2
    echo "Use Rust 1.100.1 (rustup default 1.100.1) or mingw-w64 binutils 2.44 or newer." >&2
    exit 1
  fi
  # Static CRT/libgcc so the exe needs no MinGW DLLs beside it.
  RUSTFLAGS="${RUSTFLAGS:-} -C target-feature=+crt-static" \
    cargo build ${CARGO_BUILD_FLAGS:-} --manifest-path "$crate/Cargo.toml" --release --target "$target"
  # The console front installed as dolisty.com (packaging/windows/console).
  RUSTFLAGS="${RUSTFLAGS:-} -C target-feature=+crt-static" \
    cargo build ${CARGO_BUILD_FLAGS:-} --manifest-path "$here/console/Cargo.toml" --release --target "$target"
fi

exe="$crate/target/$target/release/dolisty.exe"
icon="$crate/packaging/icons/icon.ico"
console="$here/console/target/$target/release/dolisty-console.exe"
[ -f "$exe" ] || { echo "missing $exe" >&2; exit 1; }
[ -f "$console" ] || { echo "missing $console" >&2; exit 1; }
[ -f "$icon" ] || { echo "missing $icon" >&2; exit 1; }

# The MSI's File table must carry dolisty.exe's own version (see the
# comment on the File element in dolisty.wxs): an unversioned entry makes
# upgrades keep the old exe and then remove it with the old product.
file_version="$(python3 "$here/exe-version.py" "$exe")"
case "$file_version" in
  "${version%%[-+]*}.0") ;;
  *) echo "dolisty.exe has version $file_version, expected ${version%%[-+]*}.0" >&2; exit 1 ;;
esac
[ "$(python3 "$here/exe-version.py" "$console")" = "$file_version" ] || {
  echo "the console front has version $(python3 "$here/exe-version.py" "$console"), expected $file_version" >&2; exit 1; }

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
  -D Version="$version" -D FileVersion="$file_version" -D ExePath="$exe" -D ConsolePath="$console" -D IconPath="$icon" \
  -o "$msi" "$here/dolisty.wxs")

# The install folder on the system PATH (the DolistyPath component in
# dolisty.wxs). wixl has no <Environment>, so add the row it would make:
# "=-*PATH" sets the system variable on install and removes the entry on
# uninstall; "[~];" appends to what is there.
printf 'Environment\tName\tValue\tComponent_\ns72\tl255\tL255\ts72\nEnvironment\tEnvironment\nDolistyPathEntry\t=-*PATH\t[~];[INSTALLDIR]\tDolistyPath\n' \
  > "$work/Environment.idt"
(cd "$work" && msibuild "$msi" -i Environment.idt)
sequence="$(msiinfo export "$msi" InstallExecuteSequence)"
for action in "RemoveEnvironmentStrings 3300" "WriteEnvironmentStrings 5200"; do
  set -- $action
  printf '%s\n' "$sequence" | grep -q "^$1	" ||
    msibuild "$msi" -q "INSERT INTO \`InstallExecuteSequence\` (\`Action\`, \`Sequence\`) VALUES ('$1', $2)"
done

if command -v msiinfo >/dev/null; then
  msi_file_version="$(msiinfo export "$msi" File | awk -F'\t' '$1 == "DolistyExeFile" { print $5 }')"
  [ "$msi_file_version" = "$file_version" ] || {
    echo "the MSI lists dolisty.exe as version '$msi_file_version', expected $file_version" >&2; exit 1; }
  msi_console_version="$(msiinfo export "$msi" File | awk -F'\t' '$1 == "DolistyConsoleFile" { print $5 }')"
  [ "$msi_console_version" = "$file_version" ] || {
    echo "the MSI lists dolisty.com as version '$msi_console_version', expected $file_version" >&2; exit 1; }
  msiinfo export "$msi" Environment | grep -q 'PATH.*\[INSTALLDIR\]' || {
    echo "the MSI does not put the install folder on the PATH" >&2; exit 1; }
fi

(cd "$out" && sha256sum "$(basename "$msi")" > SHA256SUMS.txt \
  && zip -j -9 "$zip" "$(basename "$msi")" SHA256SUMS.txt "$here/INSTALL.txt")

echo "built $msi"
echo "built $zip"
