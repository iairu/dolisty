#!/bin/bash

# Build All Platforms (macOS only - iOS disabled)
# This script builds the web app and macOS app

set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

echo "========================================"
echo "  TodoList - Build All Platforms"
echo "========================================"
echo ""

# Build Web
echo "📦 Building Web App..."
"$SCRIPT_DIR/build_web.sh"
echo ""

# Build macOS
echo "🔨 Building macOS App..."
echo ""

cd "$PROJECT_ROOT"

# Find Xcode
XCODE_PATH="/Applications/Xcode.app"
if [ -d "/Applications/Xcode_16.2.app" ]; then
    XCODE_PATH="/Applications/Xcode_16.2.app"
fi

sudo xcode-select -s "$XCODE_PATH" 2>/dev/null || true

xcodebuild -project TodoList.xcodeproj \
    -scheme TodoList \
    -configuration Release \
    -destination 'platform=macOS' \
    -derivedDataPath build/macos/DerivedData \
    CODE_SIGN_IDENTITY="" \
    CODE_SIGNING_REQUIRED=NO \
    CODE_SIGNING_ALLOWED=NO \
    -quiet

echo ""
echo "========================================"
echo "  ✅ Build Complete!"
echo "========================================"
echo ""
echo "  macOS App: build/macos/DerivedData/Build/Products/Release/TodoList.app"
echo ""
