#!/bin/bash

# Clean Svelte Cache Script
# Removes all Svelte/Vite build artifacts and caches

set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"
WEB_DIR="$PROJECT_ROOT/Web"

echo "🧹 Cleaning Svelte cache..."
echo ""

cd "$WEB_DIR"

# Clean node_modules
echo "   Removing node_modules..."
if [ -d "node_modules" ]; then
    rm -rf node_modules
    echo "   ✓ Removed node_modules"
else
    echo "   - node_modules not found"
fi

# Clean dist folder
echo "   Removing dist folder..."
if [ -d "dist" ]; then
    rm -rf dist
    echo "   ✓ Removed dist"
else
    echo "   - dist not found"
fi

# Clean package-lock.json (optional, uncomment if needed)
# if [ -f "package-lock.json" ]; then
#     rm package-lock.json
#     echo "   ✓ Removed package-lock.json"
# fi

# Clean Vite cache
echo "   Removing Vite cache..."
if [ -d "node_modules/.vite" ]; then
    rm -rf node_modules/.vite
    echo "   ✓ Removed node_modules/.vite"
else
    echo "   - node_modules/.vite not found"
fi

# Clean Svelte kit cache (if using SvelteKit)
echo "   Removing SvelteKit cache..."
if [ -d ".svelte-kit" ]; then
    rm -rf .svelte-kit
    echo "   ✓ Removed .svelte-kit"
else
    echo "   - .svelte-kit not found"
fi

# Clean TypeScript cache
echo "   Removing TypeScript cache..."
if [ -f "tsconfig.tsbuildinfo" ]; then
    rm tsconfig.tsbuildinfo
    echo "   ✓ Removed tsconfig.tsbuildinfo"
else
    echo "   - tsconfig.tsbuildinfo not found"
fi

# Clean any .turbo cache
echo "   Removing Turbo cache..."
if [ -d ".turbo" ]; then
    rm -rf .turbo
    echo "   ✓ Removed .turbo"
else
    echo "   - .turbo not found"
fi

echo ""
echo "✅ Svelte cache cleaned successfully!"
echo ""
echo "Next steps:"
echo "   1. cd $WEB_DIR"
echo "   2. npm install"
echo "   3. npm run dev"
