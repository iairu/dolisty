#!/bin/bash

# Build and Launch macOS App
# This is a convenience script that combines the build and launch steps

set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"

echo "🚀 Starting macOS build and launch process..."
echo ""

# First build the app
"$SCRIPT_DIR/build_macos.sh"

echo ""
echo "----------------------------------------"
echo ""

# Then launch it
"$SCRIPT_DIR/launch_macos.sh"
