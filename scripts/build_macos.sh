#!/bin/bash
set -e

# Build the Web App
echo "Building Web App..."
./scripts/build_web.sh

# Build macOS Target
echo "Building macOS App..."
xcodebuild -scheme TodoList \
    -configuration Release \
    -destination 'platform=macOS,arch=x86_64' \
    -derivedDataPath ./build/macos \
    clean build \
    CODE_SIGN_IDENTITY="" \
    CODE_SIGNING_REQUIRED=NO \
    CODE_SIGNING_ALLOWED=NO

echo "macOS Build Complete."
