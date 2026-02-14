#!/bin/bash

# Navigate to the script's directory
cd "$(dirname "$0")"

# Navigate to the project root
cd ..

# Navigate to the Web directory
cd Web

# Check if npm is installed
if ! command -v npm &> /dev/null; then
    echo "npm could not be found"
    exit 1
fi

# Install dependencies if node_modules doesn't exist
if [ ! -d "node_modules" ]; then
    echo "Installing dependencies..."
    npm install
fi

# Build the Svelte app
echo "Building Svelte app..."
npm run build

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
