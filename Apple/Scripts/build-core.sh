#!/bin/bash
# Builds the Rust core (Mobile/core, on top of Native/) as a static library
# for what Xcode is building now, into Apple/build/rust/<platform>/.
#
# Xcode runs this before compiling (the "Rust core" build phase), so
# opening Dolisty.xcodeproj and pressing Run is enough once Rust is there:
#   curl https://sh.rustup.rs -sSf | sh
#   rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios \
#     aarch64-apple-darwin x86_64-apple-darwin
#
# By hand: PLATFORM_NAME=macosx ARCHS="arm64 x86_64" Apple/Scripts/build-core.sh
set -euo pipefail

here="$(cd "$(dirname "$0")/.." && pwd)"
core="$(cd "$here/../Mobile/core" && pwd)"
platform="${PLATFORM_NAME:-macosx}"
archs="${ARCHS:-$(uname -m)}"
out="$here/build/rust/$platform"
mkdir -p "$out"

# Rust installed with rustup lives in ~/.cargo/bin, which Xcode does not
# put on PATH.
export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"
if ! command -v cargo > /dev/null; then
  echo "error: Rust is needed to build Dolisty's core. Install it from https://rustup.rs, then build again." >&2
  exit 1
fi

libs=()
for arch in $archs; do
  case "$platform/$arch" in
    iphoneos/arm64) target=aarch64-apple-ios ;;
    iphonesimulator/arm64) target=aarch64-apple-ios-sim ;;
    iphonesimulator/x86_64) target=x86_64-apple-ios ;;
    macosx/arm64) target=aarch64-apple-darwin ;;
    macosx/x86_64) target=x86_64-apple-darwin ;;
    *) echo "warning: no Rust target for $platform/$arch, skipped" >&2; continue ;;
  esac
  if command -v rustup > /dev/null && ! rustup target list --installed | grep -qx "$target"; then
    echo "Adding the Rust target $target"
    rustup target add "$target"
  fi
  # The Mac's SDK for Mac targets (the C parts of the TLS library need
  # it); iPhone targets find theirs by themselves.
  sdk=()
  case "$target" in
    *-apple-darwin) sdk=(SDKROOT="$(env -u SDKROOT xcrun --sdk macosx --show-sdk-path)") ;;
  esac
  # Xcode's own variables (SDKROOT for the iPhone, its compiler flags)
  # would also apply to the build scripts Cargo runs on this Mac, so
  # Cargo starts from a clean environment.
  env -i HOME="$HOME" PATH="$PATH" USER="${USER:-}" TMPDIR="${TMPDIR:-/tmp}" \
    ${DEVELOPER_DIR:+DEVELOPER_DIR="$DEVELOPER_DIR"} \
    ${RUSTUP_HOME:+RUSTUP_HOME="$RUSTUP_HOME"} ${CARGO_HOME:+CARGO_HOME="$CARGO_HOME"} \
    IPHONEOS_DEPLOYMENT_TARGET=15.0 MACOSX_DEPLOYMENT_TARGET=12.0 ${sdk[@]+"${sdk[@]}"} \
    cargo build --lib --release --target "$target" --manifest-path "$core/Cargo.toml"
  libs+=("$core/target/$target/release/libdolisty_mobile.a")
done

if [ ${#libs[@]} -eq 0 ]; then
  echo "error: nothing to build for $platform ($archs)" >&2
  exit 1
fi
# One library with every architecture asked for.
if [ ${#libs[@]} -eq 1 ]; then
  cp -f "${libs[0]}" "$out/libdolisty_mobile.a.tmp"
else
  lipo -create "${libs[@]}" -output "$out/libdolisty_mobile.a.tmp"
fi
if ! cmp -s "$out/libdolisty_mobile.a.tmp" "$out/libdolisty_mobile.a" 2>/dev/null; then
  mv -f "$out/libdolisty_mobile.a.tmp" "$out/libdolisty_mobile.a"
else
  rm -f "$out/libdolisty_mobile.a.tmp"
fi
echo "Rust core: $out/libdolisty_mobile.a ($archs)"
