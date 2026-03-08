#!/bin/bash

# Launch Tauri App in Development Mode
# Runs both the Vite dev server and Tauri dev

set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

echo "🚀 Launching 2DoListy Desktop App (Development Mode)"
echo ""

cd "$PROJECT_ROOT/Tauri"

# Check prerequisites
if ! command -v npm &> /dev/null; then
    echo "❌ npm not found!"
    echo "   Install Node.js from https://nodejs.org"
    exit 1
fi

if ! command -v cargo &> /dev/null; then
    echo "❌ Rust/Cargo not found!"
    echo "   Install Rust from https://rustup.rs"
    exit 1
fi

# Install dependencies if needed
if [ ! -d "node_modules" ]; then
    echo "   Installing Node dependencies..."
    npm ci
fi

echo "   Starting Tauri development environment..."
echo ""
echo "   This will:"
echo "   - Start Vite dev server (http://localhost:5173)"
echo "   - Launch Tauri desktop window"
echo "   - Enable hot-reload for web and Rust code"
echo ""
echo "   Press Ctrl+C to stop"
echo ""

# Run Tauri dev
npm run dev
