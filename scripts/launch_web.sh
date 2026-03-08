#!/bin/bash

# Launch Web App in Development Mode
# Runs the Vite dev server

set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

echo "🌐 Launching TodoList Web App (Development Mode)"
echo ""
echo "   Starting Vite dev server..."
echo ""
echo "   The app will be available at: http://localhost:5173"
echo ""
echo "   Press Ctrl+C to stop the server"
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

# Run dev server
npm run dev
