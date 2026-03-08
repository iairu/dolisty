#!/bin/bash

# Build Web App and copy to Apple/2DOListy/Resources/WebDist
# This script is used for local development builds

set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

echo "🔨 Building Web App..."
echo ""

cd "$PROJECT_ROOT/Web"

# Check if npm is available
NPM_PATH=""
if command -v npm &> /dev/null; then
    NPM_PATH=$(which npm)
elif [ -d "$HOME/.nvm" ]; then
    export NVM_DIR="$HOME/.nvm"
    [ -s "$NVM_DIR/nvm.sh" ] && \. "$NVM_DIR/nvm.sh"
    if command -v npm &> /dev/null; then
        NPM_PATH=$(which npm)
    fi
elif [ -f "/opt/homebrew/bin/npm" ]; then
    NPM_PATH="/opt/homebrew/bin/npm"
elif [ -f "/usr/local/bin/npm" ]; then
    NPM_PATH="/usr/local/bin/npm"
fi

if [ -z "$NPM_PATH" ]; then
    echo "⚠️  npm not found"
    echo "   Install Node.js from https://nodejs.org or via Homebrew: brew install node"
    exit 1
fi

echo "Using npm: $NPM_PATH"
echo ""

# Install dependencies if needed
if [ ! -d "node_modules" ]; then
    echo "📦 Installing dependencies..."
    "$NPM_PATH" ci
fi

# Build
"$NPM_PATH" run build

# Copy
rm -rf "$PROJECT_ROOT/Apple/2DOListy/Resources/WebDist"
mkdir -p "$PROJECT_ROOT/Apple/2DOListy/Resources/WebDist"
cp -r dist/* "$PROJECT_ROOT/Apple/2DOListy/Resources/WebDist/"

echo "✅ Web build complete!"
