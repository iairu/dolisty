#!/bin/bash
# Builds Dolisty for macOS from the same Rust code as the Windows and Linux
# app: one Dolisty.app for Apple silicon and Intel (a universal binary), a
# branded disk image with it, and a zip of that disk image (for browsers and
# mail that will not hand over a bare .dmg).
#
#   Native/packaging/macos/build-app.sh
#     -> Native/target/installers/Dolisty.app
#        Native/target/installers/Dolisty-<version>-macos.dmg
#        Native/target/installers/Dolisty-<version>-macos-dmg.zip
#
# Needs a Mac with the Xcode command line tools, Rust with both targets
# (`rustup target add aarch64-apple-darwin x86_64-apple-darwin`) and
# dmgbuild (`pip3 install dmgbuild`, installed on first use).
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
native="$(cd "$here/../.." && pwd)"
version="$(sed -n 's/^version *= *"\(.*\)"/\1/p' "$native/Cargo.toml" | head -n1)"
out="$native/target/installers"
app="$out/Dolisty.app"
mkdir -p "$out"

# macOS 11 (Big Sur) or newer, on either kind of Mac.
export MACOSX_DEPLOYMENT_TARGET=11.0
cd "$native"
for target in aarch64-apple-darwin x86_64-apple-darwin; do
  cargo build --release --locked --target "$target"
done

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
lipo -create -output "$app/Contents/MacOS/Dolisty" \
  target/aarch64-apple-darwin/release/dolisty \
  target/x86_64-apple-darwin/release/dolisty
lipo -info "$app/Contents/MacOS/Dolisty"
sed "s/@VERSION@/$version/g" "$here/Info.plist" > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"
printf 'APPL????' > "$app/Contents/PkgInfo"
cp "$here/Dolisty.icns" "$app/Contents/Resources/Dolisty.icns"

# Without a Developer ID the app is signed "to run locally" (ad hoc), which
# Apple silicon needs to start it at all.
codesign --force --deep --sign - "$app"
codesign --verify --verbose "$app"

dmg="$out/Dolisty-$version-macos.dmg"
if ! python3 -c "import dmgbuild" 2> /dev/null; then
  python3 -m pip install --user --quiet dmgbuild
fi
rm -f "$dmg"
python3 -m dmgbuild -s "$here/dmg/settings.py" -D app="$app" -D art="$here/dmg" "Dolisty" "$dmg"
hdiutil verify "$dmg"

zip="$out/Dolisty-$version-macos-dmg.zip"
rm -f "$zip"
(cd "$out" && zip -q "$(basename "$zip")" "$(basename "$dmg")")
ls -la "$out"
