#!/usr/bin/env bash
# Builds the Rust core for Android and writes its Kotlin bindings.
#   Mobile/build-android-core.sh [debug|release] <jniLibs dir> <kotlin out dir>
# Needs: rustup targets aarch64-linux-android armv7-linux-androideabi
# x86_64-linux-android, `cargo install cargo-ndk`, and ANDROID_NDK_HOME (or
# an NDK under ANDROID_HOME/ndk).
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
profile="${1:-release}"
jni="${2:-$here/android/app/src/main/jniLibs}"
kotlin="${3:-$here/android/app/build/generated/uniffi}"
cd "$here/core"
if [ -z "${ANDROID_NDK_HOME:-}" ]; then
  sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/Android/Sdk}}"
  ANDROID_NDK_HOME="$(ls -d "$sdk"/ndk/* 2>/dev/null | sort -V | tail -1)"
  export ANDROID_NDK_HOME
fi
flag=()
[ "$profile" = release ] && flag=(--release)
targets=(-t arm64-v8a -t armeabi-v7a -t x86_64)
[ -n "${DOLISTY_ABIS:-}" ] && { targets=(); for a in $DOLISTY_ABIS; do targets+=(-t "$a"); done; }
cargo ndk "${targets[@]}" --platform 26 -o "$jni" build --lib "${flag[@]}"
# The bindings come from the host build of the same code.
cargo build --lib
lib="target/debug/libdolisty_mobile.so"
[ -f "$lib" ] || lib="target/debug/libdolisty_mobile.dylib"
cargo run -q --bin uniffi-bindgen -- generate --library "$lib" --language kotlin --no-format --out-dir "$kotlin"
