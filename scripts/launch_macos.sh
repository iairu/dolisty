#!/bin/bash

# Launch macOS App (Debug build)
# Assumes the app has already been built

set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

APP_PATH="$PROJECT_ROOT/build/macos/DerivedData/Build/Products/Debug/TodoList.app"
RELEASE_APP_PATH="$PROJECT_ROOT/build/macos/DerivedData/Build/Products/Release/TodoList.app"

echo "🚀 Launching TodoList macOS App..."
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
        echo "   ./scripts/build_and_launch_macos.sh"
        echo ""
        echo "   Or build manually with:"
        echo "   xcodebuild -project TodoList.xcodeproj -scheme TodoList -configuration Debug"
        echo ""
        exit 1
    fi
fi

# Kill any existing instance
killall TodoList 2>/dev/null || true

# Launch the app
echo "   Launching: $APP_PATH"
open "$APP_PATH"

echo ""
echo "✅ App launched!"
