#!/usr/bin/env bash
# Builds the Rust core for iOS (device and simulator) into
# ios/Frameworks/DolistyCore.xcframework, and writes its Swift bindings to
# ios/Dolisty/Generated/. Runs on a Mac with Xcode:
#   rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
#   Mobile/build-ios-core.sh
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
cd "$here/core"
export IPHONEOS_DEPLOYMENT_TARGET=17.0
for target in aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios; do
  cargo build --lib --release --target "$target"
done
out="$here/ios/build-core"
rm -rf "$out" "$here/ios/Frameworks/DolistyCore.xcframework"
mkdir -p "$out/headers" "$out/sim" "$here/ios/Frameworks" "$here/ios/Dolisty/Generated"
cargo build --lib
cargo run -q --bin uniffi-bindgen -- generate --library target/debug/libdolisty_mobile.dylib \
  --language swift --out-dir "$out/swift"
cp "$out/swift/DolistyCore.swift" "$here/ios/Dolisty/Generated/"
cp "$out/swift/DolistyCoreFFI.h" "$out/headers/"
cp "$out/swift/DolistyCoreFFI.modulemap" "$out/headers/module.modulemap"
lipo -create target/aarch64-apple-ios-sim/release/libdolisty_mobile.a \
  target/x86_64-apple-ios/release/libdolisty_mobile.a -output "$out/sim/libdolisty_mobile.a"
xcodebuild -create-xcframework \
  -library target/aarch64-apple-ios/release/libdolisty_mobile.a -headers "$out/headers" \
  -library "$out/sim/libdolisty_mobile.a" -headers "$out/headers" \
  -output "$here/ios/Frameworks/DolistyCore.xcframework"
python3 "$here/strings/generate.py"
echo "Built ios/Frameworks/DolistyCore.xcframework and the texts"
