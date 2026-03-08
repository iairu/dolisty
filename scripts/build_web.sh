#!/bin/bash

# Navigate to the script's directory
cd "$(dirname "$0")"

# Navigate to the project root
cd ..

# Navigate to the Web directory
cd Web

# Try to find npm - check common locations
NPM_PATH=""

# Check if npm is in PATH
if command -v npm &> /dev/null; then
    NPM_PATH=$(which npm)
# Check for nvm installation
elif [ -d "$HOME/.nvm" ]; then
    export NVM_DIR="$HOME/.nvm"
    [ -s "$NVM_DIR/nvm.sh" ] && \. "$NVM_DIR/nvm.sh"
    if command -v npm &> /dev/null; then
        NPM_PATH=$(which npm)
    fi
# Check for Homebrew installation on Apple Silicon
elif [ -f "/opt/homebrew/bin/npm" ]; then
    NPM_PATH="/opt/homebrew/bin/npm"
# Check for Homebrew installation on Intel
elif [ -f "/usr/local/bin/npm" ]; then
    NPM_PATH="/usr/local/bin/npm"
fi

if [ -z "$NPM_PATH" ]; then
    echo "⚠️  npm could not be found - skipping web build"
    echo "   To build web assets, install Node.js from https://nodejs.org or via Homebrew: brew install node"
    exit 0
fi

echo "Using npm from: $NPM_PATH"

# Install dependencies if node_modules doesn't exist
if [ ! -d "node_modules" ]; then
    echo "Installing dependencies..."
    "$NPM_PATH" install
fi

# Build the Svelte app
echo "Building Svelte app..."
"$NPM_PATH" run build

# Check if build was successful
if [ $? -eq 0 ]; then
    echo "Build successful!"

    # Create the destination directory if it doesn't exist
    mkdir -p ../TodoList/Resources/WebDist

    # Copy the build artifacts from dist to WebDist
    # Note: Vite builds to 'dist' by default
    cp -R dist/* ../TodoList/Resources/WebDist/

    echo "Copied build artifacts to TodoList/Resources/WebDist"
else
    echo "Build failed!"
    exit 1
fi
