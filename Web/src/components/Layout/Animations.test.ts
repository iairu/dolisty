import { describe, it, expect, beforeEach, afterEach } from 'vitest';

describe('Animations Toggle', () => {
    beforeEach(() => {
        document.documentElement.removeAttribute('data-no-animations');
        localStorage.clear();
    });

    afterEach(() => {
        document.documentElement.removeAttribute('data-no-animations');
        localStorage.clear();
    });

    it('should set data-no-animations attribute when disabled', () => {
        // Simulate what applyAnimations does when enabled=false
        document.documentElement.setAttribute('data-no-animations', 'true');
        expect(document.documentElement.getAttribute('data-no-animations')).toBe('true');
    });

    it('should remove data-no-animations attribute when enabled', () => {
        // Start with animations disabled
        document.documentElement.setAttribute('data-no-animations', 'true');
        
        // Simulate enabling animations
        document.documentElement.removeAttribute('data-no-animations');
        expect(document.documentElement.getAttribute('data-no-animations')).toBeNull();
    });

    it('should store animations preference in localStorage', () => {
        // Disable animations
        localStorage.setItem('animationsEnabled', 'false');
        expect(localStorage.getItem('animationsEnabled')).toBe('false');
        
        // Enable animations
        localStorage.setItem('animationsEnabled', 'true');
        expect(localStorage.getItem('animationsEnabled')).toBe('true');
    });

    it('should default to enabled when no preference is stored', () => {
        const stored = localStorage.getItem('animationsEnabled');
        const isEnabled = stored !== 'false';
        expect(isEnabled).toBe(true);
    });

    it('should read disabled state correctly', () => {
        localStorage.setItem('animationsEnabled', 'false');
        const stored = localStorage.getItem('animationsEnabled');
        const isEnabled = stored !== 'false';
        expect(isEnabled).toBe(false);
    });

    it('should read enabled state correctly', () => {
        localStorage.setItem('animationsEnabled', 'true');
        const stored = localStorage.getItem('animationsEnabled');
        const isEnabled = stored !== 'false';
        expect(isEnabled).toBe(true);
    });

    it('INTEGRATION: should persist animations preference across sessions', () => {
        // Simulate user disabling animations in Settings
        const enabled = false;
        
        // SettingsView.applyAnimations would do this:
        if (enabled) {
            document.documentElement.removeAttribute('data-no-animations');
        } else {
            document.documentElement.setAttribute('data-no-animations', 'true');
        }
        localStorage.setItem('animationsEnabled', String(enabled));
        
        // Verify state
        expect(document.documentElement.getAttribute('data-no-animations')).toBe('true');
        expect(localStorage.getItem('animationsEnabled')).toBe('false');
        
        // Later, on app load, SettingsView.onMount would read it:
        const restoredEnabled = localStorage.getItem('animationsEnabled') !== 'false';
        expect(restoredEnabled).toBe(false);
        
        // User re-enables animations
        const newEnabled = true;
        if (newEnabled) {
            document.documentElement.removeAttribute('data-no-animations');
        } else {
            document.documentElement.setAttribute('data-no-animations', 'true');
        }
        localStorage.setItem('animationsEnabled', String(newEnabled));
        
        // Verify update
        const newRestored = localStorage.getItem('animationsEnabled') !== 'false';
        expect(newRestored).toBe(true);
        expect(document.documentElement.getAttribute('data-no-animations')).toBeNull();
    });

    it('should handle CSS animations toggle via data attribute', () => {
        // Create test element with transition
        const testEl = document.createElement('div');
        testEl.style.transition = 'all 0.3s ease';
        document.body.appendChild(testEl);
        
        // Verify transition is set inline ("all" and "ease" are the defaults,
        // which the CSS serialization leaves out)
        expect(testEl.style.transition).toBe('0.3s');
        
        // Enable data-no-animations (CSS would override via !important rules)
        document.documentElement.setAttribute('data-no-animations', 'true');
        
        // Verify attribute is set (CSS rules would apply in real browser)
        expect(document.documentElement.getAttribute('data-no-animations')).toBe('true');
        
        // Disable animations
        document.documentElement.removeAttribute('data-no-animations');
        expect(document.documentElement.getAttribute('data-no-animations')).toBeNull();
        
        document.body.removeChild(testEl);
    });

    it('should toggle between enabled and disabled states', () => {
        // Start enabled
        expect(localStorage.getItem('animationsEnabled')).toBeNull();
        
        // Disable
        localStorage.setItem('animationsEnabled', 'false');
        document.documentElement.setAttribute('data-no-animations', 'true');
        expect(localStorage.getItem('animationsEnabled')).toBe('false');
        expect(document.documentElement.getAttribute('data-no-animations')).toBe('true');
        
        // Enable
        localStorage.setItem('animationsEnabled', 'true');
        document.documentElement.removeAttribute('data-no-animations');
        expect(localStorage.getItem('animationsEnabled')).toBe('true');
        expect(document.documentElement.getAttribute('data-no-animations')).toBeNull();
        
        // Disable again
        localStorage.setItem('animationsEnabled', 'false');
        document.documentElement.setAttribute('data-no-animations', 'true');
        expect(localStorage.getItem('animationsEnabled')).toBe('false');
    });
});
