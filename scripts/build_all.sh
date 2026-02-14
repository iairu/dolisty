#!/bin/bash
set -e

echo "Starting Full Build Process..."

# 1. Build Web
./scripts/build_web.sh

# 2. Build iOS
./scripts/build_ios.sh

# 3. Build macOS
./scripts/build_macos.sh

echo "All builds completed successfully!"
