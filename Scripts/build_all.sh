#!/bin/bash

# Build All Platforms (Web + Tauri)
# Master build script for production releases

set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

echo "========================================"
echo "  2DoListy - Full Production Build"
echo "========================================"
echo ""

# Build Web first (Tauri needs the web dist)
echo "Step 1: Building Web Frontend"
echo "─────────────────────────────"
"$SCRIPT_DIR/build_web.sh"

echo ""
echo ""

# Build Tauri
echo "Step 2: Building Tauri Desktop App"
echo "───────────────────────────────────"
"$SCRIPT_DIR/build_tauri.sh"

echo ""
echo ""
echo "========================================"
echo "  ✅ All Builds Complete!"
echo "========================================"
echo ""
echo "  Artifacts:"
echo "  - Web:      $PROJECT_ROOT/Web/dist/"
echo "  - macOS:    $PROJECT_ROOT/Tauri/src-tauri/target/*/release/bundle/dmg/"
echo "  - Windows:  (build on Windows runner)"
echo ""
