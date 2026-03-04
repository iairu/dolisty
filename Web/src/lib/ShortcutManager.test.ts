// @vitest-environment jsdom
/**
 * Tests for ShortcutManager — single-key shortcuts, 2-key sequences, and enable/disable.
 */

import { describe, it, expect, vi, beforeEach, afterEach } from 'vitest';

// ShortcutManager is a singleton export; re-import per test group via resetModules
// to avoid stale state.

function makeKeyEvent(key: string, opts: Partial<KeyboardEvent> = {}): KeyboardEvent {
    return new KeyboardEvent('keydown', {
        key,
        bubbles: true,
        cancelable: true,
        ...opts,
    });
}

describe('ShortcutManager — single key shortcuts', () => {
    let manager: any;

    beforeEach(async () => {
        vi.resetModules();
        const mod = await import('./ShortcutManager');
        // Access the singleton
        manager = (mod as any).shortcutManager;
        manager.destroy();
        // Re-init fresh for each test — we reach into internals via prototype
        (manager as any).singleHandlers = {};
        (manager as any).sequenceHandlers = {};
        (manager as any).pendingPrefix = null;
        (manager as any).enabled = true;
        (manager as any).initialized = false;
        manager.init();
    });

    afterEach(() => {
        manager.destroy();
    });

    it('fires a registered single-key handler', () => {
        const handler = vi.fn();
        manager.on('q', handler);

        window.dispatchEvent(makeKeyEvent('q'));

        expect(handler).toHaveBeenCalledTimes(1);
    });

    it('does not fire when the key is not registered', () => {
        const handler = vi.fn();
        manager.on('q', handler);

        window.dispatchEvent(makeKeyEvent('x'));

        expect(handler).not.toHaveBeenCalled();
    });

    it('ignores keys while typing in an INPUT element', () => {
        const handler = vi.fn();
        manager.on('q', handler);

        const input = document.createElement('input');
        document.body.appendChild(input);
        input.focus();

        const event = new KeyboardEvent('keydown', { key: 'q', bubbles: true, cancelable: true });
        Object.defineProperty(event, 'target', { value: input, writable: false });
        input.dispatchEvent(event);

        document.body.removeChild(input);
        expect(handler).not.toHaveBeenCalled();
    });

    it('ignores keys while modifier keys are held', () => {
        const handler = vi.fn();
        manager.on('q', handler);

        window.dispatchEvent(makeKeyEvent('q', { metaKey: true }));
        window.dispatchEvent(makeKeyEvent('q', { ctrlKey: true }));

        expect(handler).not.toHaveBeenCalled();
    });

    it('setEnabled(false) suppresses all shortcuts', () => {
        const handler = vi.fn();
        manager.on('q', handler);
        manager.setEnabled(false);

        window.dispatchEvent(makeKeyEvent('q'));

        expect(handler).not.toHaveBeenCalled();
    });

    it('setEnabled(true) re-enables shortcuts', () => {
        const handler = vi.fn();
        manager.on('q', handler);
        manager.setEnabled(false);
        manager.setEnabled(true);

        window.dispatchEvent(makeKeyEvent('q'));

        expect(handler).toHaveBeenCalledTimes(1);
    });

    it('case-insensitive key registration', () => {
        const handler = vi.fn();
        manager.on('Q', handler); // Registered uppercase

        window.dispatchEvent(makeKeyEvent('q')); // Fired lowercase

        expect(handler).toHaveBeenCalledTimes(1);
    });
});

describe('ShortcutManager — two-key sequence shortcuts', () => {
    let manager: any;

    beforeEach(async () => {
        vi.resetModules();
        const mod = await import('./ShortcutManager');
        manager = (mod as any).shortcutManager;
        manager.destroy();
        (manager as any).singleHandlers = {};
        (manager as any).sequenceHandlers = {};
        (manager as any).pendingPrefix = null;
        (manager as any).enabled = true;
        (manager as any).initialized = false;
        manager.init();
    });

    afterEach(() => {
        manager.destroy();
    });

    it('fires g+i sequence handler', () => {
        const handler = vi.fn();
        manager.onGSequence('i', handler);

        window.dispatchEvent(makeKeyEvent('g'));
        window.dispatchEvent(makeKeyEvent('i'));

        expect(handler).toHaveBeenCalledTimes(1);
    });

    it('does not fire sequence handler for wrong second key', () => {
        const handler = vi.fn();
        manager.onGSequence('i', handler);

        window.dispatchEvent(makeKeyEvent('g'));
        window.dispatchEvent(makeKeyEvent('x'));

        expect(handler).not.toHaveBeenCalled();
    });

    it('fires v+l (onVSequence) handler', () => {
        const handler = vi.fn();
        manager.onVSequence('l', handler);

        window.dispatchEvent(makeKeyEvent('v'));
        window.dispatchEvent(makeKeyEvent('l'));

        expect(handler).toHaveBeenCalledTimes(1);
    });

    it('fires c+p (onCSequence) handler', () => {
        const handler = vi.fn();
        manager.onCSequence('p', handler);

        window.dispatchEvent(makeKeyEvent('c'));
        window.dispatchEvent(makeKeyEvent('p'));

        expect(handler).toHaveBeenCalledTimes(1);
    });
});
