# 2DOListy Build Scripts

This directory contains scripts for building and running the 2DOListy app on different platforms.

## Quick Start

### macOS App (Recommended)
Build and launch the macOS app in one command:
```bash
./Scripts/build_macos.sh && ./Scripts/launch_macos.sh
```

### Web App (Development)
Run the web app with hot reload:
```bash
./Scripts/launch_web.sh
```

## Available Scripts

| Script | Description |
|--------|-------------|
| `build_all.sh` | **Main script** - Builds web assets and compiles macOS app |
| `build_macos.sh` | Builds the macOS wrapper application |
| `build_web.sh` | Builds the web app and copies to `Apple/2DOListy/Resources/WebDist/` |
| `launch_macos.sh` | Launches the already-built macOS app |
| `launch_web.sh` | Runs the web app in development mode (Vite dev server) |
| `generate_icons.sh` | Generates app icons from `assets/icon.png` (requires ImageMagick) |
| `build_ios.sh` | ℹ️ iOS is currently disabled - shows info message |

## Requirements

### For macOS App
- **Xcode 14+** - Install from App Store
- **Node.js 18+** - Install via:
  - Homebrew: `brew install node`
  - nvm: Follow instructions at https://github.com/nvm-sh/nvm
  - Official installer: https://nodejs.org

### For Web App
- **Node.js 18+** (see above)

### For Icon Generation
- **ImageMagick** - Install via: `brew install imagemagick`

## Build Outputs

### macOS App
- **Debug**: `Apple/build/macos/DerivedData/Build/Products/Debug/2DOListy.app`
- **Release**: `Apple/build/macos/DerivedData/Build/Products/Release/2DOListy.app`

### Web App
- **Development**: Runs on `http://localhost:5173`
- **Production**: `Web/dist/` (also copied to `Apple/2DOListy/Resources/WebDist/`)

## Troubleshooting

### "npm not found"
Install Node.js:
```bash
brew install node
```

### "ImageMagick not found"
Install ImageMagick:
```bash
brew install imagemagick
```

### Xcode version issues
Select the correct Xcode version:
```bash
sudo xcode-select -s /Applications/Xcode.app
```

### App won't launch
1. Kill any existing instances: `killall 2DOListy`
2. Rebuild: `./Scripts/build_macos.sh`
3. Check Console.app for error messages

## Architecture Note

The macOS app is a **WebView wrapper** around the web app:
- All UI is rendered by the Svelte web app
- Data is stored in `UserDefaults` (localStorage equivalent)
- No Core Data or CloudKit dependencies
- Single codebase for macOS and Web platforms
