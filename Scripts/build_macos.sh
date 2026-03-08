#!/bin/bash

# Build macOS App Only
# Does not build web assets - assumes they already exist in Apple/2DOListy/Resources/WebDist/

set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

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
echo "✅ macOS build complete!"
echo ""
echo "   App: Apple/build/macos/DerivedData/Build/Products/Release/2DOListy.app"
