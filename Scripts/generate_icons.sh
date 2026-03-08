#!/bin/bash

# Generate App Icons for Tauri
# Creates icons for macOS, Windows, and Linux from a source PNG
# Requires ImageMagick (brew install imagemagick)

set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$(dirname "$SCRIPT_DIR")"

SOURCE_ICON="$PROJECT_ROOT/Assets/icon.png"
TAURI_ICONS_DIR="$PROJECT_ROOT/Tauri/src-tauri/icons"

# Check if source icon exists
if [ ! -f "$SOURCE_ICON" ]; then
    echo "❌ Error: Source icon not found at $SOURCE_ICON"
    echo "   Please create a 1024x1024 PNG icon at Assets/icon.png"
    exit 1
fi

# Check if ImageMagick is installed
if ! command -v convert &> /dev/null; then
    echo "❌ Error: ImageMagick not found. Install with: brew install imagemagick"
    exit 1
fi

echo "🎨 Generating Tauri app icons from $SOURCE_ICON..."
echo ""

# Create icons directory if it doesn't exist
mkdir -p "$TAURI_ICONS_DIR"

echo "   Generating icon sizes..."

# PNG icons for all platforms
convert "$SOURCE_ICON" -resize 32x32 "$TAURI_ICONS_DIR/32x32.png"
convert "$SOURCE_ICON" -resize 128x128 "$TAURI_ICONS_DIR/128x128.png"
convert "$SOURCE_ICON" -resize 256x256 "$TAURI_ICONS_DIR/128x128@2x.png"
convert "$SOURCE_ICON" -resize 512x512 "$TAURI_ICONS_DIR/512x512.png"

# macOS icns (requires iconutil)
echo "   Generating macOS .icns..."
mkdir -p "$TAURI_ICONS_DIR/icon.iconset"
convert "$SOURCE_ICON" -resize 16x16 "$TAURI_ICONS_DIR/icon.iconset/icon_16x16.png"
convert "$SOURCE_ICON" -resize 32x32 "$TAURI_ICONS_DIR/icon.iconset/icon_16x16@2x.png"
convert "$SOURCE_ICON" -resize 32x32 "$TAURI_ICONS_DIR/icon.iconset/icon_32x32.png"
convert "$SOURCE_ICON" -resize 64x64 "$TAURI_ICONS_DIR/icon.iconset/icon_32x32@2x.png"
convert "$SOURCE_ICON" -resize 128x128 "$TAURI_ICONS_DIR/icon.iconset/icon_128x128.png"
convert "$SOURCE_ICON" -resize 256x256 "$TAURI_ICONS_DIR/icon.iconset/icon_128x128@2x.png"
convert "$SOURCE_ICON" -resize 256x256 "$TAURI_ICONS_DIR/icon.iconset/icon_256x256.png"
convert "$SOURCE_ICON" -resize 512x512 "$TAURI_ICONS_DIR/icon.iconset/icon_256x256@2x.png"
convert "$SOURCE_ICON" -resize 512x512 "$TAURI_ICONS_DIR/icon.iconset/icon_512x512.png"
convert "$SOURCE_ICON" -resize 1024x1024 "$TAURI_ICONS_DIR/icon.iconset/icon_512x512@2x.png"

# Convert to icns (macOS only)
if command -v iconutil &> /dev/null; then
    iconutil -c icns "$TAURI_ICONS_DIR/icon.iconset" -o "$TAURI_ICONS_DIR/icon.icns"
    rm -rf "$TAURI_ICONS_DIR/icon.iconset"
else
    echo "   ⚠️  iconutil not found, skipping .icns generation (macOS only)"
fi

# Windows ICO (multiple sizes in one file)
echo "   Generating Windows .ico..."
convert "$SOURCE_ICON" -resize 256x256 "$TAURI_ICONS_DIR/temp_icon.ico"
convert "$TAURI_ICONS_DIR/temp_icon.ico" -resize 48x48 "$TAURI_ICONS_DIR/icon_48x48.ico"
convert "$SOURCE_ICON" -resize 32x32 "$TAURI_ICONS_DIR/icon_32x32.ico"
convert "$SOURCE_ICON" -resize 16x16 "$TAURI_ICONS_DIR/icon_16x16.ico"

# Combine into single ICO file (ImageMagick can do this)
convert "$TAURI_ICONS_DIR/icon_16x16.ico" \
        "$TAURI_ICONS_DIR/icon_32x32.ico" \
        "$TAURI_ICONS_DIR/icon_48x48.ico" \
        "$TAURI_ICONS_DIR/temp_icon.ico" \
        "$TAURI_ICONS_DIR/icon.ico"

rm -f "$TAURI_ICONS_DIR/temp_icon.ico" \
      "$TAURI_ICONS_DIR/icon_16x16.ico" \
      "$TAURI_ICONS_DIR/icon_32x32.ico" \
      "$TAURI_ICONS_DIR/icon_48x48.ico"

echo ""
echo "✅ Icon generation complete!"
echo ""
echo "   Generated icons:"
echo "   - PNG: 32x32, 128x128, 256x256, 512x512"
echo "   - macOS: icon.icns"
echo "   - Windows: icon.ico"
echo ""
echo "   Files saved to: $TAURI_ICONS_DIR"
echo ""
