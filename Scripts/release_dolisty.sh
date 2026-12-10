#!/usr/bin/env bash
# Build the Dolisty installers on this machine and publish them as a GitHub
# release, without GitHub Actions.
#
# Builds (into dist/release-<version>/):
#   Linux AppImage and .deb  (cargo-packager 0.11.8)
#   Windows MSI and its zip  (packaging/windows/build-msi.sh: mingw-w64 + wixl)
#   Android APK              (only with --android; needs ANDROID_HOME with
#                             NDK 29.0.14206865, cargo-ndk and JDK 17+)
#   macOS .dmg and its zip   (only with --mac: a Mac app needs a Mac to build,
#                             so this takes the dolisty-macos artifact of the
#                             newest successful dolisty.yml run on master,
#                             which Native/packaging/macos/build-app.sh made)
# then creates the release "dolisty-v<version>" on the commit that origin's
# master points to (the tag is made by GitHub, and no workflow listens for it).
#
# Requirements on Debian/Ubuntu:
#   rustup target add x86_64-pc-windows-gnu
#   apt install mingw-w64 wixl msitools zip python3 libfuse2 file
#   cargo install cargo-packager --locked --version 0.11.8
#   gh (signed in, with write access to the repository)
#
# The AppImage and .deb need the glibc of the machine they were built on, so
# build them on Ubuntu 22.04 (glibc 2.35, as the old CI did) or in an
# ubuntu:22.04 container to keep them running on older distributions.
#
# Usage: Scripts/release_dolisty.sh [--android] [--mac] [--no-publish]
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
repo="${DOLISTY_REPO:-iairu/dolisty}"
android=0 mac=0 publish=1
for a in "$@"; do
  case "$a" in
    --android) android=1 ;;
    --mac) mac=1 ;;
    --no-publish) publish=0 ;;
    *) echo "unknown option $a" >&2; exit 2 ;;
  esac
done

version="$(sed -n 's/^version *= *"\(.*\)"/\1/p' "$root/Native/Cargo.toml" | head -n1)"
tag="dolisty-v$version"
out="$root/dist/release-$version"
rm -rf "$out" && mkdir -p "$out"
echo "Dolisty $version -> $out"

# Linux
(
  cd "$root/Native"
  export APPIMAGE_EXTRACT_AND_RUN=1
  cargo build --release --locked
  # cargo-packager caches its AppRun launcher as rwxr--r--, and appimagetool
  # refuses a launcher other users cannot execute: fetch it, widen it, pack.
  cargo packager --release --formats appimage >/dev/null 2>&1 || true
  chmod 755 "$HOME"/.cache/.cargo-packager/AppImage/AppRun-* 2>/dev/null || true
  cargo packager --release --formats appimage,deb
  packaging/verify.sh x86_64-unknown-linux-gnu || echo "warning: verify.sh failed" >&2
)
cp "$root"/Native/target/installers/*"$version"*.AppImage "$root"/Native/target/installers/*"$version"*.deb "$out/"

# Windows
CARGO_BUILD_FLAGS=--locked "$root/packaging/windows/build-msi.sh"
cp "$root/dist/Dolisty-$version-x64.msi" "$root/dist/Dolisty-$version-windows-x64-msi.zip" "$out/"

# Android
if [ "$android" = 1 ]; then
  (cd "$root/Mobile/android" && ./gradlew assembleRelease --console=plain)
  cp "$root/Mobile/android/app/build/outputs/apk/release/app-release.apk" "$out/Dolisty-$version-android.apk"
fi

# macOS, from CI
if [ "$mac" = 1 ]; then
  run="$(gh run list --repo "$repo" --workflow dolisty.yml --branch master --status success \
    --limit 1 --json databaseId --jq '.[0].databaseId')"
  gh run download "$run" --repo "$repo" --name dolisty-macos --dir "$out"
  ls "$out"/*"$version"*-macos.dmg >/dev/null || {
    echo "the newest Mac build is not version $version" >&2
    exit 1
  }
fi

(cd "$out" && sha256sum -- * > SHA256SUMS.txt)
ls -l "$out"

if [ "$publish" = 1 ]; then
  sha="$(git -C "$root" ls-remote origin refs/heads/master | cut -f1)"
  gh release create "$tag" "$out"/* --repo "$repo" --target "$sha" \
    --title "Dolisty $version" --notes-file "$root/Native/packaging/RELEASE_NOTES.md"
fi
