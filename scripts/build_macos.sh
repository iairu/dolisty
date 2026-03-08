#!/bin/bash

# Build macOS App Only
# Does not build web assets - assumes they already exist in TodoList/Resources/WebDist/

set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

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
echo "✅ macOS build complete!"
echo ""
echo "   App: build/macos/DerivedData/Build/Products/Release/TodoList.app"
