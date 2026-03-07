# macOS App Fixes for Safari 15.6 Compatibility

## Issues Identified

1. **Adapter Detection Problem**: The web app wasn't properly detecting when it was running in the macOS WKWebView vs. a regular browser
2. **Bridge Callback Mismatch**: The JSBridge.swift was using `window.JSBridge.callbacks` but the web code expected `window['callback_' + callbackId]`
3. **No Fallback Mechanism**: When the bridge failed, there was no fallback to localStorage
4. **Settings Modal Flashing**: CSS rendering issues specific to Safari 15.6

## Changes Made

### 1. Web/src/services/Adapter.ts

**Enhanced Adapter Detection:**
```typescript
function isNativeEnvironment(): boolean {
    const w = window as any;
    return !!(w.webkit && w.webkit.messageHandlers && w.webkit.messageHandlers.nativeApp);
}
```

**Added Comprehensive Logging:**
- Logs adapter detection process
- Shows which adapter is being used
- Helps debug bridge availability issues

**NativeIOSAdapter Improvements:**
- Added `bridgeAvailable` flag to check bridge status on initialization
- Implemented `fallbackToLocalStorage()` method for all data operations
- Added exponential backoff retry logic (3 retries)
- Better error handling with detailed console logging
- Graceful degradation: if bridge fails, falls back to localStorage automatically

**Fallback Operations Supported:**
- getTasks/saveTask/deleteTask
- getProjects/saveProject/deleteProject
- getProjectGroups/saveProjectGroup/deleteProjectGroup
- getSections/saveSection/deleteSection
- getActionLogs/logAction
- getCloudValue/setCloudValue

### 2. TodoList/Services/JSBridge.swift

**Fixed Callback Mechanism:**
```swift
// OLD (broken):
let js = "window.JSBridge.callbacks['\(callbackId)'] && window.JSBridge.callbacks['\(callbackId)'](\(jsonString)); delete window.JSBridge.callbacks['\(callbackId)'];"

// NEW (fixed):
let js = "if (window['callback_\(callbackId)']) { window['callback_\(callbackId)'](\(jsonString)); delete window['callback_\(callbackId)']; }"
```

This now matches the callback pattern expected by the web code.

### 3. Web/src/components/Layout/SettingsView.svelte

**Safari 15.6 CSS Fixes:**
```css
.modal-backdrop {
    -webkit-backface-visibility: hidden;
    backface-visibility: hidden;
}

.modal {
    -webkit-backface-visibility: hidden;
    backface-visibility: hidden;
    will-change: transform, opacity;
}
```

These properties prevent:
- Flash of unstyled content
- Layout thrashing during transitions
- Modal visibility issues

## How It Works Now

### Normal Operation (Bridge Available)
1. App loads in WKWebView
2. Adapter detects `window.webkit.messageHandlers.nativeApp`
3. NativeIOSAdapter is selected
4. All data operations go through the bridge to CoreData
5. Data persists across app restarts

### Fallback Operation (Bridge Unavailable)
1. If bridge initialization fails or times out
2. NativeIOSAdapter automatically falls back to localStorage
3. All data operations use localStorage instead
4. Data still persists (in WebView's localStorage)
5. Console shows warnings about fallback mode

### Debug Output
When running the macOS app, check the Safari Web Inspector console for:
```
[Adapter] Detecting environment...
[Adapter] window.webkit: object
[Adapter] window.webkit.messageHandlers: object
[Adapter] window.webkit.messageHandlers.nativeApp: object
[Adapter] Using adapter: NativeIOSAdapter (WKWebView bridge)
[NativeIOSAdapter] Bridge available: true
```

Or if fallback occurs:
```
[NativeIOSAdapter] Bridge not available, falling back to localStorage for getTasks
[NativeIOSAdapter] Fallback to localStorage for: getTasks
```

## Testing Recommendations

1. **Clean Build**: Run `./scripts/build_macos.sh` to rebuild everything
2. **Check Console**: Open Safari > Develop > [Your Mac] > TodoList to see console logs
3. **Test Persistence**:
   - Add tasks
   - Close and reopen app
   - Tasks should persist
4. **Test Settings**:
   - Open settings (comma key or button)
   - Change theme
   - Close and reopen
   - Theme should persist
5. **Test Game Mode**:
   - Enable in settings
   - Close and reopen app
   - Game mode should still be enabled
6. **Test Project/Group Deletion**:
   - Create projects and groups
   - Try deleting them
   - Should work without issues

## Safari 15.6 Compatibility Notes

### Supported Features
- ✅ `crypto.randomUUID()`
- ✅ `localStorage`
- ✅ `WKWebView` message handlers
- ✅ `Promise.all()`
- ✅ `async/await`
- ✅ CSS `backface-visibility`
- ✅ CSS `will-change`

### Known Limitations
- Some modern CSS features may not work
- Web Inspector debugging is limited compared to newer Safari
- Performance may be slower than newer Safari versions

## Build Instructions

```bash
# Build web app and copy to macOS resources
cd /Users/iairu/Desktop/todolist
./scripts/build_web.sh

# Build macOS app
./scripts/build_macos.sh

# Or build everything at once
./scripts/build_all.sh
```

## Files Modified

1. `/Web/src/services/Adapter.ts` - Enhanced adapter with fallback
2. `/TodoList/Services/JSBridge.swift` - Fixed callback mechanism
3. `/Web/src/components/Layout/SettingsView.svelte` - Safari 15.6 CSS fixes

## Next Steps

1. Build and test the macOS app
2. Verify all data persistence works correctly
3. Test on actual macOS 12 with Safari 15.6
4. Monitor console logs for any bridge issues
5. If issues persist, check if localStorage fallback is being triggered
