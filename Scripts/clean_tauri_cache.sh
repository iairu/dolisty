#!/bin/bash

# Clean Tauri Cache Script
# Removes all Tauri build artifacts and caches

set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
TAURI_DIR="$PROJECT_ROOT/Tauri"

echo "🧹 Cleaning Tauri cache..."
echo ""

cd "$TAURI_DIR"

# Clean Rust build artifacts
echo "   Removing Rust build artifacts..."
if [ -d "src-tauri/target" ]; then
    rm -rf src-tauri/target
    echo "   ✓ Removed src-tauri/target"
else
    echo "   - src-tauri/target not found"
fi

# Clean Tauri generated files
echo "   Removing Tauri generated files..."
if [ -d "src-tauri/gen" ]; then
    rm -rf src-tauri/gen
    echo "   ✓ Removed src-tauri/gen"
else
    echo "   - src-tauri/gen not found"
fi

# Clean node_modules
echo "   Removing node_modules..."
if [ -d "node_modules" ]; then
    rm -rf node_modules
    echo "   ✓ Removed node_modules"
else
    echo "   - node_modules not found"
fi

# Clean package-lock.json (optional, uncomment if needed)
# if [ -f "package-lock.json" ]; then
#     rm package-lock.json
#     echo "   ✓ Removed package-lock.json"
# fi

# Clean dist folder
echo "   Removing dist folder..."
if [ -d "dist" ]; then
    rm -rf dist
    echo "   ✓ Removed dist"
else
    echo "   - dist not found"
fi

# Clean Cargo lock
echo "   Removing Cargo.lock..."
if [ -f "src-tauri/Cargo.lock" ]; then
    rm src-tauri/Cargo.lock
    echo "   ✓ Removed src-tauri/Cargo.lock"
else
    echo "   - src-tauri/Cargo.lock not found"
fi

echo ""
echo "✅ Tauri cache cleaned successfully!"
echo ""
echo "Next steps:"
echo "   1. cd $TAURI_DIR"
echo "   2. npm install"
echo "   3. npm run tauri dev"
