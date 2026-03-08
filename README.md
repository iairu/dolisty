
![2DoListy Logo](Assets/logo.png)

# 2DoListy

Todo List Application for macOS, iOS and Web

## Desktop App (Tauri)

The desktop application is built with [Tauri v2](https://tauri.app) and targets:
- **macOS**: 12.0 (Monterey) and later - Universal binary (Intel + Apple Silicon)
- **Windows**: Windows 10 (64-bit) and later

### Quick Start

```bash
# Install dependencies
cd Tauri && npm install

# Run in development mode
npm run dev

# Build for production
npm run build
```

See [Tauri/README.md](Tauri/README.md) for detailed instructions.

## Web App

The web application is built with Svelte 5 and Vite.

```bash
cd Web && npm install
npm run dev
```

## Status

Work in Progress

---

**Note**: The legacy Apple/Swift native app has been replaced with the Tauri cross-platform solution for better maintainability and feature parity.