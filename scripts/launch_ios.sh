#!/bin/bash
set -e

# Config
SIM_NAME="iPhone 14 Pro"
BUNDLE_ID="com.example.todolist" # Adjust if needed, usually passed in xcodebuild
APP_PATH="./build/ios/Build/Products/Release-iphonesimulator/TodoList.app"

if [ ! -d "$APP_PATH" ]; then
    echo "App not found at $APP_PATH. Building first..."
    ./scripts/build_ios.sh
fi

# Get Bundle ID from Info.plist if possible, or use hardcoded/inferred
# Using PlistBuddy to extract Bundle ID
BUNDLE_ID=$(/usr/libexec/PlistBuddy -c "Print CFBundleIdentifier" "$APP_PATH/Info.plist")

echo "Booting Simulator ($SIM_NAME)..."
xcrun simctl boot "$SIM_NAME" 2>/dev/null || true
xcrun simctl bootstatus "$SIM_NAME"

echo "Installing App..."
xcrun simctl install "$SIM_NAME" "$APP_PATH"

echo "Launching App ($BUNDLE_ID)..."
xcrun simctl launch "$SIM_NAME" "$BUNDLE_ID"
