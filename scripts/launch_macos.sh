#!/bin/bash
set -e

APP_PATH="./build/macos/Build/Products/Release/TodoList.app"

if [ ! -d "$APP_PATH" ]; then
    echo "App not found at $APP_PATH. Building first..."
    ./scripts/build_macos.sh
fi

echo "Launching macOS App..."
open "$APP_PATH"
