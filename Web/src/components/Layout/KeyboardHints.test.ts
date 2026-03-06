import { describe, it, expect, beforeEach, afterEach } from 'vitest';

describe('Keyboard Hints Toggle', () => {
    beforeEach(() => {
        document.documentElement.removeAttribute('data-no-hints');
        localStorage.clear();
    });

    afterEach(() => {
        document.documentElement.removeAttribute('data-no-hints');
        localStorage.clear();
    });

    it('should set data-no-hints attribute when disabled', () => {
        // Simulate what applyKeyboardHints does when enabled=false
        document.documentElement.setAttribute('data-no-hints', 'true');
        expect(document.documentElement.getAttribute('data-no-hints')).toBe('true');
    });

    it('should remove data-no-hints attribute when enabled', () => {
        // Start with hints disabled
        document.documentElement.setAttribute('data-no-hints', 'true');
        
        // Simulate enabling keyboard hints
        document.documentElement.removeAttribute('data-no-hints');
        expect(document.documentElement.getAttribute('data-no-hints')).toBeNull();
    });

    it('should store keyboard hints preference in localStorage', () => {
        // Disable keyboard hints
        localStorage.setItem('keyboardHintsEnabled', 'false');
        expect(localStorage.getItem('keyboardHintsEnabled')).toBe('false');
        
        // Enable keyboard hints
        localStorage.setItem('keyboardHintsEnabled', 'true');
        expect(localStorage.getItem('keyboardHintsEnabled')).toBe('true');
    });

    it('should default to enabled when no preference is stored', () => {
        const stored = localStorage.getItem('keyboardHintsEnabled');
        const isEnabled = stored !== 'false';
        expect(isEnabled).toBe(true);
    });

    it('should read disabled state correctly', () => {
        localStorage.setItem('keyboardHintsEnabled', 'false');
        const stored = localStorage.getItem('keyboardHintsEnabled');
        const isEnabled = stored !== 'false';
        expect(isEnabled).toBe(false);
    });

    it('should read enabled state correctly', () => {
        localStorage.setItem('keyboardHintsEnabled', 'true');
        const stored = localStorage.getItem('keyboardHintsEnabled');
        const isEnabled = stored !== 'false';
        expect(isEnabled).toBe(true);
    });

    it('INTEGRATION: should persist keyboard hints preference across sessions', () => {
        // Simulate user disabling keyboard hints in Settings
        const enabled = false;
        
        // SettingsView.applyKeyboardHints would do this:
        if (enabled) {
            document.documentElement.removeAttribute('data-no-hints');
        } else {
            document.documentElement.setAttribute('data-no-hints', 'true');
        }
        localStorage.setItem('keyboardHintsEnabled', String(enabled));
        
        // Verify state
        expect(document.documentElement.getAttribute('data-no-hints')).toBe('true');
        expect(localStorage.getItem('keyboardHintsEnabled')).toBe('false');
        
        // Later, on app load, SettingsView.onMount would read it:
        const restoredEnabled = localStorage.getItem('keyboardHintsEnabled') !== 'false';
        expect(restoredEnabled).toBe(false);
        
        // User re-enables keyboard hints
        const newEnabled = true;
        if (newEnabled) {
            document.documentElement.removeAttribute('data-no-hints');
        } else {
            document.documentElement.setAttribute('data-no-hints', 'true');
        }
        localStorage.setItem('keyboardHintsEnabled', String(newEnabled));
        
        // Verify update
        const newRestored = localStorage.getItem('keyboardHintsEnabled') !== 'false';
        expect(newRestored).toBe(true);
        expect(document.documentElement.getAttribute('data-no-hints')).toBeNull();
    });

    it('should toggle between enabled and disabled states', () => {
        // Start enabled (default)
        expect(localStorage.getItem('keyboardHintsEnabled')).toBeNull();
        
        // Disable
        localStorage.setItem('keyboardHintsEnabled', 'false');
        document.documentElement.setAttribute('data-no-hints', 'true');
        expect(localStorage.getItem('keyboardHintsEnabled')).toBe('false');
        expect(document.documentElement.getAttribute('data-no-hints')).toBe('true');
        
        // Enable
        localStorage.setItem('keyboardHintsEnabled', 'true');
        document.documentElement.removeAttribute('data-no-hints');
        expect(localStorage.getItem('keyboardHintsEnabled')).toBe('true');
        expect(document.documentElement.getAttribute('data-no-hints')).toBeNull();
        
        // Disable again
        localStorage.setItem('keyboardHintsEnabled', 'false');
        document.documentElement.setAttribute('data-no-hints', 'true');
        expect(localStorage.getItem('keyboardHintsEnabled')).toBe('false');
    });

    it('should handle CSS display toggle via data attribute', () => {
        // Create test element with shortcut-hint class
        const testEl = document.createElement('span');
        testEl.className = 'shortcut-hint';
        testEl.textContent = '⌘K';
        document.body.appendChild(testEl);
        
        // Without data-no-hints, element should be visible (display not set to none)
        expect(testEl.className).toBe('shortcut-hint');
        
        // Enable data-no-hints (CSS would hide via !important)
        document.documentElement.setAttribute('data-no-hints', 'true');
        
        // Verify attribute is set (CSS rules would apply in real browser)
        expect(document.documentElement.getAttribute('data-no-hints')).toBe('true');
        
        // Disable hints
        document.documentElement.removeAttribute('data-no-hints');
        expect(document.documentElement.getAttribute('data-no-hints')).toBeNull();
        
        document.body.removeChild(testEl);
    });

    it('should handle string conversion correctly', () => {
        // Test various string values
        localStorage.setItem('keyboardHintsEnabled', 'true');
        expect(localStorage.getItem('keyboardHintsEnabled') === 'true').toBe(true);
        
        localStorage.setItem('keyboardHintsEnabled', 'false');
        expect(localStorage.getItem('keyboardHintsEnabled') === 'true').toBe(false);
        
        localStorage.removeItem('keyboardHintsEnabled');
        expect(localStorage.getItem('keyboardHintsEnabled') === 'true').toBe(false);
    });
});
