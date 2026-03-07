#!/bin/bash

# Generate App Icons for macOS and iOS from assets/icon.png
# Requires ImageMagick (brew install imagemagick)

set -e

SOURCE_ICON="assets/icon.png"
APP_ICON_DIR="TodoList/Assets.xcassets/AppIcon.appiconset"

# Check if source icon exists
if [ ! -f "$SOURCE_ICON" ]; then
    echo "Error: Source icon not found at $SOURCE_ICON"
    exit 1
fi

# Check if ImageMagick is installed
if ! command -v convert &> /dev/null; then
    echo "Error: ImageMagick not found. Install with: brew install imagemagick"
    exit 1
fi

echo "Generating app icons from $SOURCE_ICON..."

# Create AppIcon directory if it doesn't exist
mkdir -p "$APP_ICON_DIR"

# macOS icons
echo "Generating macOS icons..."
convert "$SOURCE_ICON" -resize 16x16 "$APP_ICON_DIR/icon_16x16.png"
convert "$SOURCE_ICON" -resize 32x32 "$APP_ICON_DIR/icon_16x16@2x.png"
convert "$SOURCE_ICON" -resize 32x32 "$APP_ICON_DIR/icon_32x32.png"
convert "$SOURCE_ICON" -resize 64x64 "$APP_ICON_DIR/icon_32x32@2x.png"
convert "$SOURCE_ICON" -resize 128x128 "$APP_ICON_DIR/icon_128x128.png"
convert "$SOURCE_ICON" -resize 256x256 "$APP_ICON_DIR/icon_128x128@2x.png"
convert "$SOURCE_ICON" -resize 256x256 "$APP_ICON_DIR/icon_256x256.png"
convert "$SOURCE_ICON" -resize 512x512 "$APP_ICON_DIR/icon_256x256@2x.png"
convert "$SOURCE_ICON" -resize 512x512 "$APP_ICON_DIR/icon_512x512.png"
convert "$SOURCE_ICON" -resize 1024x1024 "$APP_ICON_DIR/icon_512x512@2x.png"

# iOS icon (1024x1024 for iOS App Store)
echo "Generating iOS icon..."
convert "$SOURCE_ICON" -resize 1024x1024 "$APP_ICON_DIR/icon_1024x1024.png"

# Update Contents.json
echo "Updating Contents.json..."
cat > "$APP_ICON_DIR/Contents.json" << 'EOF'
{
  "images" : [
    {
      "filename" : "icon_16x16.png",
      "idiom" : "mac",
      "scale" : "1x",
      "size" : "16x16"
    },
    {
      "filename" : "icon_16x16@2x.png",
      "idiom" : "mac",
      "scale" : "2x",
      "size" : "16x16"
    },
    {
      "filename" : "icon_32x32.png",
      "idiom" : "mac",
      "scale" : "1x",
      "size" : "32x32"
    },
    {
      "filename" : "icon_32x32@2x.png",
      "idiom" : "mac",
      "scale" : "2x",
      "size" : "32x32"
    },
    {
      "filename" : "icon_128x128.png",
      "idiom" : "mac",
      "scale" : "1x",
      "size" : "128x128"
    },
    {
      "filename" : "icon_128x128@2x.png",
      "idiom" : "mac",
      "scale" : "2x",
      "size" : "128x128"
    },
    {
      "filename" : "icon_256x256.png",
      "idiom" : "mac",
      "scale" : "1x",
      "size" : "256x256"
    },
    {
      "filename" : "icon_256x256@2x.png",
      "idiom" : "mac",
      "scale" : "2x",
      "size" : "256x256"
    },
    {
      "filename" : "icon_512x512.png",
      "idiom" : "mac",
      "scale" : "1x",
      "size" : "512x512"
    },
    {
      "filename" : "icon_512x512@2x.png",
      "idiom" : "mac",
      "scale" : "2x",
      "size" : "512x512"
    },
    {
      "filename" : "icon_1024x1024.png",
      "idiom" : "universal",
      "platform" : "ios",
      "size" : "1024x1024"
    }
  ],
  "info" : {
    "author" : "xcode",
    "version" : 1
  }
}
EOF

echo "✓ Icon generation complete!"
echo "  - macOS icons: 16x16, 32x32, 128x128, 256x256, 512x512 (all with @2x)"
echo "  - iOS icon: 1024x1024"
echo "  - Files saved to $APP_ICON_DIR"
