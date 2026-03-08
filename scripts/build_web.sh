#!/bin/bash

# Build Web App and copy to TodoList/Resources/WebDist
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
echo "🌐 Building web app..."
"$NPM_PATH" run build

# Copy to Resources
echo ""
echo "📋 Copying web assets to TodoList/Resources/WebDist/..."
cd "$PROJECT_ROOT"
mkdir -p "$PROJECT_ROOT/TodoList/Resources/WebDist"
rm -rf "$PROJECT_ROOT/TodoList/Resources/WebDist"/*
cp -R "$PROJECT_ROOT/Web/dist/"* "$PROJECT_ROOT/TodoList/Resources/WebDist/"

echo ""
echo "✅ Web build complete!"
echo ""
echo "📁 Contents of WebDist:"
ls -la "$PROJECT_ROOT/TodoList/Resources/WebDist/"
