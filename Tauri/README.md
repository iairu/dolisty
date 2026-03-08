# 2DoListy - Tauri Desktop App

A cross-platform todo list application built with [Tauri v2](https://tauri.app) and Svelte 5.

## System Requirements

### Development
- **Node.js** 20+ 
- **Rust** 1.77.2+ (install via [rustup](https://rustup.rs))
- **macOS**: Xcode Command Line Tools, macOS 13+ SDK
- **Windows**: Visual Studio Build Tools 2019+, WebView2

### Runtime
- **macOS**: macOS 12.0 (Monterey) or later
- **Windows**: Windows 10 (64-bit) or later

## Project Structure

```
Tauri/
├── src-tauri/           # Rust backend
│   ├── src/
│   │   ├── lib.rs      # Tauri app entry point
│   │   └── main.rs     # Main binary
│   ├── capabilities/    # App permissions
│   ├── icons/          # App icons
│   ├── Cargo.toml      # Rust dependencies
│   └── tauri.conf.json # Tauri configuration
├── package.json        # NPM scripts
└── README.md
```

## Getting Started

### 1. Install Dependencies

```bash
# Install Node.js dependencies
npm install

# Install Rust (if not already installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### 2. Development

Run the app in development mode with hot-reload:

```bash
npm run dev
```

This will:
1. Start the Vite dev server for the Svelte frontend (port 5173)
2. Launch the Tauri desktop window
3. Enable hot-reloading for both frontend and Rust code

### 3. Build for Production

#### Build for current platform:
```bash
npm run build
```

#### Platform-specific builds:

**macOS (Intel):**
```bash
npm run build:macos
```

**macOS (Universal - Intel + Apple Silicon):**
```bash
npm run build:macos-universal
```

**Windows:**
```bash
npm run build:windows
```

Build artifacts will be in:
- macOS: `src-tauri/target/*/release/bundle/dmg/*.dmg`
- Windows: `src-tauri/target/*/release/bundle/nsis/*.exe`

## Configuration

### Tauri Configuration (`src-tauri/tauri.conf.json`)

Key settings:
- **productName**: App name displayed to users
- **identifier**: Bundle identifier (reverse-DNS format)
- **build.frontendDist**: Path to built web assets
- **build.beforeDevCommand**: Command to run before dev mode
- **build.beforeBuildCommand**: Command to run before production build
- **bundle.macOS.minimumSystemVersion**: Minimum macOS version (10.15+)
- **bundle.windows**: Windows installer configuration

### Rust Dependencies (`src-tauri/Cargo.toml`)

Main dependencies:
- `tauri`: Core Tauri framework
- `tauri-plugin-log`: Logging functionality
- `serde`/`serde_json`: JSON serialization
- `winreg`: Windows registry access (Windows only)

## CI/CD Pipeline

The GitHub Actions workflow (`.github/workflows/tauri_release.yml`) automatically:

1. **Builds Web Frontend**: Compiles Svelte app to static assets
2. **Builds macOS Universal**: Creates DMG for Intel + Apple Silicon
3. **Builds Windows x64**: Creates NSIS installer and MSI
4. **Creates Release**: Packages artifacts on version tags

### Triggering a Release

```bash
# Tag a release version
git tag v1.0.0
git push origin v1.0.0
```

This will trigger the release workflow which:
- Builds for all platforms
- Creates a GitHub release with installers
- Makes binaries available for download

## Architecture

### Frontend (Svelte 5)
- Located in `/Web` directory
- Built with Vite
- Uses Svelte 5 Runes for state management
- Provides UI, routing, and business logic

### Backend (Rust + Tauri)
- Native window management
- System tray integration
- File system access
- Native notifications
- Auto-updates

### Communication
- Frontend ↔ Backend via Tauri Commands
- IPC through `@tauri-apps/api`
- Type-safe RPC calls

## Troubleshooting

### Build fails with "unable to find web assets"
Ensure the Web frontend is built:
```bash
cd ../Web && npm run build
```

### Rust compilation errors
Update Rust toolchain:
```bash
rustup update
```

### macOS: "App can't be opened"
Right-click → Open, or disable Gatekeeper temporarily:
```bash
sudo spctl --master-disable
```

### Windows: WebView2 missing
The installer includes WebView2, or users can download from:
https://developer.microsoft.com/en-us/microsoft-edge/webview2/

## Adding Native Features

### 1. Add Tauri Plugin

```bash
cd src-tauri
cargo add tauri-plugin-dialog
```

### 2. Enable in `tauri.conf.json`

```json
{
  "app": {
    "withGlobalTauri": true
  }
}
```

### 3. Use in Rust (`lib.rs`)

```rust
use tauri_plugin_dialog::DialogExt;

tauri::Builder::default()
    .plugin(tauri_plugin_dialog::init())
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
```

### 4. Call from Frontend

```typescript
import { open } from '@tauri-apps/plugin-dialog';

const selected = await open();
```

## Performance Optimization

The release build profile is optimized for size:

```toml
[profile.release]
panic = "abort"
codegen-units = 1
lto = true
opt-level = "s"
strip = true
```

This produces smaller binaries but increases build time.

## Security

- CSP (Content Security Policy) configured in `tauri.conf.json`
- Capabilities system controls API access
- No remote code execution by default
- All APIs are opt-in via permissions

## Resources

- [Tauri Documentation](https://tauri.app)
- [Tauri v2 Migration Guide](https://tauri.app/start/migrate/from-tauri-1)
- [Svelte 5 Documentation](https://svelte.dev/docs)
- [Rust Programming Language](https://www.rust-lang.org)

## License

MIT License - See LICENSE file for details.
