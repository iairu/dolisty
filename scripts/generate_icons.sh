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

# iOS icons
echo "Generating iOS icons..."
# iPhone
convert "$SOURCE_ICON" -resize 40x40 "$APP_ICON_DIR/icon_40x40@2x~iphone.png"
convert "$SOURCE_ICON" -resize 60x60 "$APP_ICON_DIR/icon_60x60@2x~iphone.png"
convert "$SOURCE_ICON" -resize 60x60 "$APP_ICON_DIR/icon_60x60@3x~iphone.png"
convert "$SOURCE_ICON" -resize 80x80 "$APP_ICON_DIR/icon_80x80@2x~iphone.png"
convert "$SOURCE_ICON" -resize 120x120 "$APP_ICON_DIR/icon_120x120@3x~iphone.png"
convert "$SOURCE_ICON" -resize 87x87 "$APP_ICON_DIR/icon_87x87@3x~iphone.png"
convert "$SOURCE_ICON" -resize 120x120 "$APP_ICON_DIR/icon_120x120@2x~iphone.png"
convert "$SOURCE_ICON" -resize 180x180 "$APP_ICON_DIR/icon_180x180@3x~iphone.png"

# iPad
convert "$SOURCE_ICON" -resize 20x20 "$APP_ICON_DIR/icon_20x20~ipad.png"
convert "$SOURCE_ICON" -resize 40x40 "$APP_ICON_DIR/icon_40x40@2x~ipad.png"
convert "$SOURCE_ICON" -resize 29x29 "$APP_ICON_DIR/icon_29x29~ipad.png"
convert "$SOURCE_ICON" -resize 58x58 "$APP_ICON_DIR/icon_58x58@2x~ipad.png"
convert "$SOURCE_ICON" -resize 40x40 "$APP_ICON_DIR/icon_40x40~ipad.png"
convert "$SOURCE_ICON" -resize 80x80 "$APP_ICON_DIR/icon_80x80@2x~ipad.png"
convert "$SOURCE_ICON" -resize 76x76 "$APP_ICON_DIR/icon_76x76~ipad.png"
convert "$SOURCE_ICON" -resize 152x152 "$APP_ICON_DIR/icon_152x152@2x~ipad.png"
convert "$SOURCE_ICON" -resize 167x167 "$APP_ICON_DIR/icon_167x167@2x~ipad.png"

# iOS Marketing
convert "$SOURCE_ICON" -resize 1024x1024 "$APP_ICON_DIR/icon_1024x1024.png"

# Update Contents.json with all iOS and macOS icons
echo "Updating Contents.json..."
cat > "$APP_ICON_DIR/Contents.json" << 'EOF'
{
  "images" : [
    {
      "idiom" : "iphone",
      "scale" : "2x",
      "size" : "20x20",
      "filename" : "icon_40x40@2x~iphone.png"
    },
    {
      "idiom" : "iphone",
      "scale" : "3x",
      "size" : "20x20",
      "filename" : "icon_60x60@3x~iphone.png"
    },
    {
      "idiom" : "iphone",
      "scale" : "2x",
      "size" : "29x29",
      "filename" : "icon_58x58@2x~iphone.png"
    },
    {
      "idiom" : "iphone",
      "scale" : "3x",
      "size" : "29x29",
      "filename" : "icon_87x87@3x~iphone.png"
    },
    {
      "idiom" : "iphone",
      "scale" : "2x",
      "size" : "40x40",
      "filename" : "icon_80x80@2x~iphone.png"
    },
    {
      "idiom" : "iphone",
      "scale" : "3x",
      "size" : "40x40",
      "filename" : "icon_120x120@3x~iphone.png"
    },
    {
      "idiom" : "iphone",
      "scale" : "2x",
      "size" : "60x60",
      "filename" : "icon_120x120@2x~iphone.png"
    },
    {
      "idiom" : "iphone",
      "scale" : "3x",
      "size" : "60x60",
      "filename" : "icon_180x180@3x~iphone.png"
    },
    {
      "idiom" : "ipad",
      "scale" : "1x",
      "size" : "20x20",
      "filename" : "icon_20x20~ipad.png"
    },
    {
      "idiom" : "ipad",
      "scale" : "2x",
      "size" : "20x20",
      "filename" : "icon_40x40@2x~ipad.png"
    },
    {
      "idiom" : "ipad",
      "scale" : "1x",
      "size" : "29x29",
      "filename" : "icon_29x29~ipad.png"
    },
    {
      "idiom" : "ipad",
      "scale" : "2x",
      "size" : "29x29",
      "filename" : "icon_58x58@2x~ipad.png"
    },
    {
      "idiom" : "ipad",
      "scale" : "1x",
      "size" : "40x40",
      "filename" : "icon_40x40~ipad.png"
    },
    {
      "idiom" : "ipad",
      "scale" : "2x",
      "size" : "40x40",
      "filename" : "icon_80x80@2x~ipad.png"
    },
    {
      "idiom" : "ipad",
      "scale" : "1x",
      "size" : "76x76",
      "filename" : "icon_76x76~ipad.png"
    },
    {
      "idiom" : "ipad",
      "scale" : "2x",
      "size" : "76x76",
      "filename" : "icon_152x152@2x~ipad.png"
    },
    {
      "idiom" : "ipad",
      "scale" : "2x",
      "size" : "83.5x83.5",
      "filename" : "icon_167x167@2x~ipad.png"
    },
    {
      "idiom" : "ios-marketing",
      "scale" : "1x",
      "size" : "1024x1024",
      "filename" : "icon_1024x1024.png"
    },
    {
      "idiom" : "mac",
      "scale" : "1x",
      "size" : "16x16",
      "filename" : "icon_16x16.png"
    },
    {
      "idiom" : "mac",
      "scale" : "2x",
      "size" : "16x16",
      "filename" : "icon_16x16@2x.png"
    },
    {
      "idiom" : "mac",
      "scale" : "1x",
      "size" : "32x32",
      "filename" : "icon_32x32.png"
    },
    {
      "idiom" : "mac",
      "scale" : "2x",
      "size" : "32x32",
      "filename" : "icon_32x32@2x.png"
    },
    {
      "idiom" : "mac",
      "scale" : "1x",
      "size" : "128x128",
      "filename" : "icon_128x128.png"
    },
    {
      "idiom" : "mac",
      "scale" : "2x",
      "size" : "128x128",
      "filename" : "icon_128x128@2x.png"
    },
    {
      "idiom" : "mac",
      "scale" : "1x",
      "size" : "256x256",
      "filename" : "icon_256x256.png"
    },
    {
      "idiom" : "mac",
      "scale" : "2x",
      "size" : "256x256",
      "filename" : "icon_256x256@2x.png"
    },
    {
      "idiom" : "mac",
      "scale" : "1x",
      "size" : "512x512",
      "filename" : "icon_512x512.png"
    },
    {
      "idiom" : "mac",
      "scale" : "2x",
      "size" : "512x512",
      "filename" : "icon_512x512@2x.png"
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
echo "  - iOS icons: All required sizes for iPhone and iPad"
echo "  - Files saved to $APP_ICON_DIR"
