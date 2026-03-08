#!/bin/bash

# Launch macOS App (Debug build)
# Assumes the app has already been built

set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

APP_PATH="$PROJECT_ROOT/Apple/build/macos/DerivedData/Build/Products/Debug/2DOListy.app"
RELEASE_APP_PATH="$PROJECT_ROOT/Apple/build/macos/DerivedData/Build/Products/Release/2DOListy.app"

echo "🚀 Launching 2DOListy macOS App..."
echo ""

# Check for Debug build first, then Release
if [ ! -d "$APP_PATH" ]; then
    if [ -d "$RELEASE_APP_PATH" ]; then
        APP_PATH="$RELEASE_APP_PATH"
        echo "   Using Release build..."
    else
        echo "❌ App not found!"
        echo ""
        echo "   Please build the app first:"
        echo "   ./Scripts/build_macos.sh"
        echo ""
        exit 1
    fi
fi

# Kill any existing instance
killall 2DOListy 2>/dev/null || true

# Launch the app
echo "   Launching: $APP_PATH"
open "$APP_PATH"

echo ""
echo "✅ App launched!"
