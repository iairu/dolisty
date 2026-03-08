#!/bin/bash

# Build Web App for Production
# Compiles Svelte app to static assets in Web/dist/

set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

echo "🔨 Building 2DoListy Web App..."
echo ""

cd "$PROJECT_ROOT/Web"

# Check if npm is available
if ! command -v npm &> /dev/null; then
    echo "❌ npm not found!"
    echo "   Install Node.js from https://nodejs.org or via Homebrew: brew install node"
    exit 1
fi

# Install dependencies if needed
if [ ! -d "node_modules" ]; then
    echo "   Installing dependencies..."
    npm ci
fi

# Build
echo "   Running production build..."
npm run build

echo ""
echo "✅ Web build complete!"
echo ""
echo "   Output directory: $PROJECT_ROOT/Web/dist/"
echo ""
