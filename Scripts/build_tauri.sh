#!/bin/bash

# Build Tauri App for macOS and Windows
# Creates platform-specific binaries

set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

echo "🏗️  Building 2DoListy Desktop App (Tauri)..."
echo ""

# Check prerequisites
echo "   Checking prerequisites..."

# Check for Node.js
if ! command -v npm &> /dev/null; then
    echo "❌ npm not found!"
    echo "   Install Node.js from https://nodejs.org"
    exit 1
fi

# Check for Rust
if ! command -v cargo &> /dev/null; then
    echo "❌ Rust/Cargo not found!"
    echo "   Install Rust from https://rustup.rs"
    echo "   Run: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    exit 1
fi

echo "   ✓ Node.js: $(node --version)"
echo "   ✓ Rust: $(rustc --version)"
echo ""

cd "$PROJECT_ROOT/Tauri"

# Install Node dependencies if needed
if [ ! -d "node_modules" ]; then
    echo "   Installing Node dependencies..."
    npm ci
fi

# Determine build target
TARGET="${1:-}"

if [ -z "$TARGET" ]; then
    # Auto-detect platform
    if [[ "$OSTYPE" == "darwin"* ]]; then
        echo "   Detected macOS, building for current architecture..."
        ARCH=$(uname -m)
        if [ "$ARCH" = "arm64" ]; then
            echo "   Apple Silicon detected (aarch64)"
            rustup target add aarch64-apple-darwin 2>/dev/null || true
            TARGET="aarch64-apple-darwin"
        else
            echo "   Intel Mac detected (x86_64)"
            rustup target add x86_64-apple-darwin 2>/dev/null || true
            TARGET="x86_64-apple-darwin"
        fi
    else
        echo "   Building for current platform..."
        TARGET=""
    fi
fi

# Add Rust target if specified
if [ -n "$TARGET" ]; then
    echo "   Adding Rust target: $TARGET"
    rustup target add "$TARGET" 2>/dev/null || true
    echo ""
    echo "   Building Tauri app for $TARGET..."
    echo "   (this may take a while on first build)"
    npm run build -- --target "$TARGET"
else
    echo "   Building Tauri app..."
    echo "   (this may take a while on first build)"
    npm run build
fi

echo ""
echo "✅ Tauri build complete!"
echo ""
echo "   Build artifacts location:"
if [ -n "$TARGET" ]; then
    echo "   - macOS App: $PROJECT_ROOT/Tauri/src-tauri/target/$TARGET/release/bundle/macos/"
    echo "   - macOS DMG: $PROJECT_ROOT/Tauri/src-tauri/target/$TARGET/release/bundle/dmg/"
else
    echo "   - Check $PROJECT_ROOT/Tauri/src-tauri/target/ for build artifacts"
fi
echo ""
