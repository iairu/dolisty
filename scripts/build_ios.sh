#!/bin/bash
set -e

# Build the Web App
echo "Building Web App..."
./scripts/build_web.sh

# Build iOS Target
echo "Building iOS App..."
xcodebuild -scheme TodoList \
    -configuration Release \
    -destination 'platform=iOS Simulator,name=iPhone 14 Pro' \
    -derivedDataPath ./build/ios \
    clean build \
    CODE_SIGN_IDENTITY="" \
    CODE_SIGNING_REQUIRED=NO \
    CODE_SIGNING_ALLOWED=NO

echo "iOS Build Complete."
