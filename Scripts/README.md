# 2DoListy Build Scripts

This directory contains scripts for building and running the 2DoListy app on different platforms using Tauri.

## Quick Start

### Desktop App (Tauri - macOS + Windows)
Build and run in development mode:
```bash
./Scripts/launch_tauri.sh
```

### Web App (Development)
Run the web app with hot reload:
```bash
./Scripts/launch_web.sh
```

### Production Build
Build for all platforms:
```bash
./Scripts/build_all.sh
```

## Available Scripts

| Script | Description |
|--------|-------------|
| `build_all.sh` | **Master script** - Builds web assets and Tauri desktop app |
| `build_web.sh` | Builds the web app (Svelte → static assets) |
| `build_tauri.sh` | Builds Tauri desktop app for current platform |
| `launch_tauri.sh` | Runs Tauri app in development mode with hot-reload |
| `launch_web.sh` | Runs web app in development mode (Vite dev server) |
| `generate_icons.sh` | Generates app icons from `Assets/icon.png` (requires ImageMagick) |

## Requirements

### For Tauri Desktop App
- **Node.js 20+** - Install via:
  - Homebrew: `brew install node`
  - nvm: Follow instructions at https://github.com/nvm-sh/nvm
  - Official installer: https://nodejs.org
- **Rust 1.77.2+** - Install via:
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```
- **macOS**: Xcode Command Line Tools (`xcode-select --install`)
- **Windows**: Visual Studio Build Tools 2019+ with C++ workload

### For Web App
- **Node.js 20+** (see above)

### For Icon Generation
- **ImageMagick** - Install via: `brew install imagemagick`

## Build Outputs

### Tauri Desktop App
- **macOS**: `Tauri/src-tauri/target/*/release/bundle/dmg/*.dmg`
- **Windows**: `Tauri/src-tauri/target/*/release/bundle/nsis/*.exe`

### Web App
- **Development**: Runs on `http://localhost:5173`
- **Production**: `Web/dist/`

## Development Workflow

### 1. First Time Setup
```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install Node dependencies
cd Tauri && npm install
cd ../Web && npm install
```

### 2. Daily Development
```bash
# Launch Tauri dev environment (recommended)
./Scripts/launch_tauri.sh

# Or launch web-only for faster iteration
./Scripts/launch_web.sh
```

### 3. Production Build
```bash
# Build everything
./Scripts/build_all.sh

# Or build individually
./Scripts/build_web.sh
./Scripts/build_tauri.sh
```

## Platform-Specific Builds

### macOS Universal (Intel + Apple Silicon)
```bash
cd Tauri
npm run build:macos-universal
```

### Windows x64 (must run on Windows)
```bash
cd Tauri
npm run build:windows
```

## Troubleshooting

### "npm not found"
Install Node.js:
```bash
brew install node
```

### "cargo not found"
Install Rust:
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

### "ImageMagick not found"
Install ImageMagick:
```bash
brew install imagemagick
```

### Build fails with "unable to find web assets"
Build the web frontend first:
```bash
./Scripts/build_web.sh
```

### Rust compilation errors on first build
Update Rust toolchain:
```bash
rustup update
```

### macOS: "App can't be opened"
For development builds, right-click → Open, or:
```bash
xattr -cr /path/to/app.app
```

### Windows: WebView2 missing
The NSIS installer includes WebView2. For manual installation:
https://developer.microsoft.com/en-us/microsoft-edge/webview2/

## Architecture

The 2DoListy app uses a **Tauri + Svelte** architecture:

```
┌─────────────────────────────────────┐
│         Tauri (Rust Backend)        │
│  - Native window management         │
│  - System tray integration          │
│  - File system access               │
│  - Native notifications             │
└─────────────────────────────────────┘
                  ↕ IPC
┌─────────────────────────────────────┐
│       Svelte 5 (Frontend)           │
│  - UI rendering                     │
│  - State management                 │
│  - Business logic                   │
│  - Routing                          │
└─────────────────────────────────────┘
```

### Benefits
- **Single codebase** for macOS and Windows
- **Small binary size** (~10-15 MB vs ~100+ MB for Electron)
- **Native performance** (Rust backend)
- **Modern web stack** (Svelte 5, Vite)
- **Secure by default** (capability-based permissions)

## CI/CD Integration

The GitHub Actions workflow automatically:
1. Builds web frontend
2. Builds macOS universal binary
3. Builds Windows x64 installer
4. Creates GitHub release with artifacts

See `.github/workflows/tauri_release.yml` for details.

## Resources

- [Tauri Documentation](https://tauri.app)
- [Svelte 5 Documentation](https://svelte.dev/docs)
- [Rust Programming Language](https://www.rust-lang.org)
