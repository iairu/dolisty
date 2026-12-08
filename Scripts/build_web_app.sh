#!/usr/bin/env bash
# Build the Dolisty web app (the Rust app in Native/ compiled to
# WebAssembly) into website/app, which dolisty.vercel.app serves at /app.
#
# Needs: rustup target add wasm32-unknown-unknown; cargo install --locked trunk
set -euo pipefail
cd "$(dirname "$0")/../Native"
trunk build --release
rm -rf ../website/app
mkdir -p ../website/app
cp -r target/web/. ../website/app/
rm -f ../website/app/.trunk-lock
echo "Built the web app into website/app ($(du -sh ../website/app | cut -f1))."
