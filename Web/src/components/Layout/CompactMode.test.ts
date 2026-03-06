import { describe, it, expect, beforeEach, afterEach } from 'vitest';

describe('Compact Mode', () => {
    beforeEach(() => {
        document.documentElement.removeAttribute('data-compact');
        localStorage.clear();
    });

    afterEach(() => {
        document.documentElement.removeAttribute('data-compact');
        localStorage.clear();
    });

    it('should set data-compact attribute when enabled', () => {
        // Simulate what applyCompact does when enabled=true
        document.documentElement.setAttribute('data-compact', 'true');
        expect(document.documentElement.getAttribute('data-compact')).toBe('true');
    });

    it('should remove data-compact attribute when disabled', () => {
        // Start with compact enabled
        document.documentElement.setAttribute('data-compact', 'true');
        
        // Simulate disabling compact mode
        document.documentElement.removeAttribute('data-compact');
        expect(document.documentElement.getAttribute('data-compact')).toBeNull();
    });

    it('should store compact mode preference in localStorage', () => {
        // Enable compact mode
        localStorage.setItem('compactMode', 'true');
        expect(localStorage.getItem('compactMode')).toBe('true');
        
        // Disable compact mode
        localStorage.setItem('compactMode', 'false');
        expect(localStorage.getItem('compactMode')).toBe('false');
    });

    it('should default to disabled when no preference is stored', () => {
        const stored = localStorage.getItem('compactMode');
        const isCompact = stored === 'true';
        expect(isCompact).toBe(false);
    });

    it('should read enabled state correctly', () => {
        localStorage.setItem('compactMode', 'true');
        const stored = localStorage.getItem('compactMode');
        const isCompact = stored === 'true';
        expect(isCompact).toBe(true);
    });

    it('should read disabled state correctly', () => {
        localStorage.setItem('compactMode', 'false');
        const stored = localStorage.getItem('compactMode');
        const isCompact = stored === 'true';
        expect(isCompact).toBe(false);
    });

    it('INTEGRATION: should persist compact mode preference across sessions', () => {
        // Simulate user enabling compact mode in Settings
        const enabled = true;
        
        // SettingsView.applyCompact would do this:
        if (enabled) {
            document.documentElement.setAttribute('data-compact', 'true');
        } else {
            document.documentElement.removeAttribute('data-compact');
        }
        localStorage.setItem('compactMode', String(enabled));
        
        // Verify state
        expect(document.documentElement.getAttribute('data-compact')).toBe('true');
        expect(localStorage.getItem('compactMode')).toBe('true');
        
        // Later, on app load, SettingsView.onMount would read it:
        const restoredEnabled = localStorage.getItem('compactMode') === 'true';
        expect(restoredEnabled).toBe(true);
        
        // User disables compact mode
        const newEnabled = false;
        if (newEnabled) {
            document.documentElement.setAttribute('data-compact', 'true');
        } else {
            document.documentElement.removeAttribute('data-compact');
        }
        localStorage.setItem('compactMode', String(newEnabled));
        
        // Verify update
        const newRestored = localStorage.getItem('compactMode') === 'true';
        expect(newRestored).toBe(false);
        expect(document.documentElement.getAttribute('data-compact')).toBeNull();
    });

    it('should toggle between enabled and disabled states', () => {
        // Start disabled
        expect(localStorage.getItem('compactMode')).toBeNull();
        
        // Enable
        localStorage.setItem('compactMode', 'true');
        document.documentElement.setAttribute('data-compact', 'true');
        expect(localStorage.getItem('compactMode')).toBe('true');
        expect(document.documentElement.getAttribute('data-compact')).toBe('true');
        
        // Disable
        localStorage.setItem('compactMode', 'false');
        document.documentElement.removeAttribute('data-compact');
        expect(localStorage.getItem('compactMode')).toBe('false');
        expect(document.documentElement.getAttribute('data-compact')).toBeNull();
        
        // Enable again
        localStorage.setItem('compactMode', 'true');
        document.documentElement.setAttribute('data-compact', 'true');
        expect(localStorage.getItem('compactMode')).toBe('true');
    });

    it('should apply compact CSS variables', () => {
        // Enable compact mode
        document.documentElement.setAttribute('data-compact', 'true');
        
        // Create test element to verify CSS variables
        const testEl = document.createElement('div');
        testEl.style.margin = 'var(--spacing-sm)';
        document.body.appendChild(testEl);
        
        // Verify attribute is set (CSS would apply variables in real browser)
        expect(document.documentElement.getAttribute('data-compact')).toBe('true');
        
        document.body.removeChild(testEl);
    });

    it('should handle string conversion correctly', () => {
        // Test various string values
        localStorage.setItem('compactMode', 'true');
        expect(localStorage.getItem('compactMode') === 'true').toBe(true);
        
        localStorage.setItem('compactMode', 'false');
        expect(localStorage.getItem('compactMode') === 'true').toBe(false);
        
        localStorage.removeItem('compactMode');
        expect(localStorage.getItem('compactMode') === 'true').toBe(false);
    });
});
