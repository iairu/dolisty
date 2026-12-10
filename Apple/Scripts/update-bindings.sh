#!/bin/bash
# Writes the Swift bindings of the Rust core (Apple/Core/) after its
# interface (Mobile/core/src/lib.rs) changed. Runs on macOS or Linux.
set -euo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
cd "$here/../Mobile/core"
cargo build --lib
lib=target/debug/libdolisty_mobile.dylib
[ -f "$lib" ] || lib=target/debug/libdolisty_mobile.so
tmp="$(mktemp -d)"
cargo run -q --bin uniffi-bindgen -- generate --library "$lib" --language swift --out-dir "$tmp" --no-format
cp "$tmp/DolistyCore.swift" "$here/Core/DolistyCore.swift"
cp "$tmp/DolistyCoreFFI.h" "$here/Core/DolistyCoreFFI/DolistyCoreFFI.h"
cp "$tmp/DolistyCoreFFI.modulemap" "$here/Core/DolistyCoreFFI/module.modulemap"
rm -rf "$tmp"
echo "Updated Apple/Core"
