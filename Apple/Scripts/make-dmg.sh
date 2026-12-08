#!/bin/bash
# Builds the Mac app (Release, Apple silicon and Intel in one) and packs it
# into a branded disk image:
#   Apple/Scripts/make-dmg.sh                 -> Apple/build/Dolisty-<version>-macos.dmg
#   Apple/Scripts/make-dmg.sh path/to/Dolisty.app [out.dmg]
#
# Needs Xcode (14.2 or newer), Rust (see build-core.sh) and dmgbuild
# (`pip3 install --user dmgbuild`, installed on first use).
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
app="${1:-}"
if [ -z "$app" ]; then
  xcodebuild -project "$here/Dolisty.xcodeproj" -scheme "Dolisty macOS" -configuration Release \
    -destination 'generic/platform=macOS' -derivedDataPath "$here/build/DerivedData" \
    ARCHS="arm64 x86_64" ONLY_ACTIVE_ARCH=NO build | grep -E "error:|warning: .*deprecated|BUILD" || true
  app="$here/build/DerivedData/Build/Products/Release/Dolisty.app"
fi
[ -d "$app" ] || { echo "No app at $app" >&2; exit 1; }
version="$(/usr/libexec/PlistBuddy -c 'Print CFBundleShortVersionString' "$app/Contents/Info.plist")"
out="${2:-$here/build/Dolisty-$version-macos.dmg}"
mkdir -p "$(dirname "$out")"

# Without a Developer ID the app is signed "to run locally" (ad hoc), which
# Apple silicon needs to start it at all.
codesign --force --deep --sign - "$app"

if ! python3 -c "import dmgbuild" 2> /dev/null; then
  python3 -m pip install --user --quiet dmgbuild
fi
rm -f "$out"
python3 -m dmgbuild -s "$here/Scripts/dmg/settings.py" -D app="$app" -D art="$here/Scripts/dmg" "Dolisty" "$out"
echo "Built $out"
