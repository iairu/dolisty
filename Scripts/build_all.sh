#!/bin/bash

# Build All Platforms (macOS only - iOS disabled)
# This script builds the web app and macOS app

set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

echo "========================================"
echo "  2DOListy - Build All Platforms"
echo "========================================"
echo ""

# Build Web
echo "📦 Building Web App..."
"$SCRIPT_DIR/build_web.sh"
echo ""

# Build macOS
echo "🔨 Building macOS App..."
echo ""

cd "$PROJECT_ROOT/Apple"

# Find Xcode
XCODE_PATH="/Applications/Xcode.app"
if [ -d "/Applications/Xcode_16.2.app" ]; then
    XCODE_PATH="/Applications/Xcode_16.2.app"
fi

export DEVELOPER_DIR="$XCODE_PATH/Contents/Developer"

xcodebuild -project 2DOListy.xcodeproj \
    -scheme 2DOListy \
    -configuration Release \
    -destination 'platform=macOS' \
    -derivedDataPath build/macos/DerivedData \
    MACOSX_DEPLOYMENT_TARGET=12.0 \
    CODE_SIGN_IDENTITY="" \
    CODE_SIGNING_REQUIRED=NO \
    CODE_SIGNING_ALLOWED=NO \
    -quiet

echo ""
echo "========================================"
echo "  ✅ Build Complete!"
echo "========================================"
echo ""
echo "  macOS App: Apple/build/macos/DerivedData/Build/Products/Release/2DOListy.app"
echo ""
