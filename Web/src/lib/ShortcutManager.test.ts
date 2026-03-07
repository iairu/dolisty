// @vitest-environment jsdom
/**
 * Tests for ShortcutManager — single-key shortcuts, 2-key sequences, and enable/disable.
 * Also tests for modifier shortcuts (Cmd+Z, Cmd+Y for undo/redo).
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

describe('ShortcutManager — modifier key shortcuts (Cmd+Z, Cmd+Y)', () => {
    let manager: any;

    beforeEach(async () => {
        vi.resetModules();
        const mod = await import('./ShortcutManager');
        manager = (mod as any).shortcutManager;
        manager.destroy();
        (manager as any).singleHandlers = {};
        (manager as any).sequenceHandlers = {};
        (manager as any).modifierHandlers = [];
        (manager as any).pendingPrefix = null;
        (manager as any).enabled = true;
        (manager as any).initialized = false;
        manager.init();
    });

    afterEach(() => {
        manager.destroy();
    });

    it('fires Cmd+Z handler', () => {
        const handler = vi.fn();
        manager.onModifier('z', handler);

        window.dispatchEvent(makeKeyEvent('z', { metaKey: true }));

        expect(handler).toHaveBeenCalledTimes(1);
    });

    it('fires Ctrl+Y handler', () => {
        const handler = vi.fn();
        manager.onModifier('y', handler);

        window.dispatchEvent(makeKeyEvent('y', { ctrlKey: true }));

        expect(handler).toHaveBeenCalledTimes(1);
    });

    it('modifier shortcuts work even while typing in INPUT', () => {
        const handler = vi.fn();
        manager.onModifier('z', handler);

        const input = document.createElement('input');
        document.body.appendChild(input);
        input.focus();

        const event = new KeyboardEvent('keydown', { 
            key: 'z', 
            bubbles: true, 
            cancelable: true,
            metaKey: true
        });
        Object.defineProperty(event, 'target', { value: input, writable: false });
        input.dispatchEvent(event);

        document.body.removeChild(input);
        expect(handler).toHaveBeenCalledTimes(1);
    });

    it('does not fire modifier shortcut without modifier key', () => {
        const handler = vi.fn();
        manager.onModifier('z', handler);

        window.dispatchEvent(makeKeyEvent('z'));

        expect(handler).not.toHaveBeenCalled();
    });

    it('does not fire modifier shortcut with Alt key', () => {
        const handler = vi.fn();
        manager.onModifier('z', handler);

        window.dispatchEvent(makeKeyEvent('z', { metaKey: true, altKey: true }));

        expect(handler).not.toHaveBeenCalled();
    });

    it('case-insensitive modifier key registration', () => {
        const handler = vi.fn();
        manager.onModifier('Z', handler); // Registered uppercase

        window.dispatchEvent(makeKeyEvent('z', { metaKey: true })); // Fired lowercase

        expect(handler).toHaveBeenCalledTimes(1);
    });

    it('multiple modifier shortcuts', () => {
        const undoHandler = vi.fn();
        const redoHandler = vi.fn();
        
        manager.onModifier('z', undoHandler);
        manager.onModifier('y', redoHandler);

        window.dispatchEvent(makeKeyEvent('z', { metaKey: true }));
        window.dispatchEvent(makeKeyEvent('y', { metaKey: true }));

        expect(undoHandler).toHaveBeenCalledTimes(1);
        expect(redoHandler).toHaveBeenCalledTimes(1);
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

    it('sequence times out after 800ms', async () => {
        const handler = vi.fn();
        manager.onGSequence('i', handler);

        window.dispatchEvent(makeKeyEvent('g'));
        
        // Wait for timeout
        await new Promise(resolve => setTimeout(resolve, 850));
        
        window.dispatchEvent(makeKeyEvent('i'));

        expect(handler).not.toHaveBeenCalled();
    });
});

describe('ShortcutManager — comprehensive keyboard shortcuts', () => {
    let manager: any;

    beforeEach(async () => {
        vi.resetModules();
        const mod = await import('./ShortcutManager');
        manager = (mod as any).shortcutManager;
        manager.destroy();
        (manager as any).singleHandlers = {};
        (manager as any).sequenceHandlers = {};
        (manager as any).modifierHandlers = [];
        (manager as any).pendingPrefix = null;
        (manager as any).enabled = true;
        (manager as any).initialized = false;
        manager.init();
    });

    afterEach(() => {
        manager.destroy();
    });

    it('all navigation shortcuts work', () => {
        const inboxHandler = vi.fn();
        const todayHandler = vi.fn();
        const upcomingHandler = vi.fn();
        
        manager.onGSequence('i', inboxHandler);
        manager.onGSequence('t', todayHandler);
        manager.onGSequence('u', upcomingHandler);

        // Go to Inbox
        window.dispatchEvent(makeKeyEvent('g'));
        window.dispatchEvent(makeKeyEvent('i'));
        expect(inboxHandler).toHaveBeenCalledTimes(1);

        // Go to Today
        window.dispatchEvent(makeKeyEvent('g'));
        window.dispatchEvent(makeKeyEvent('t'));
        expect(todayHandler).toHaveBeenCalledTimes(1);

        // Go to Upcoming
        window.dispatchEvent(makeKeyEvent('g'));
        window.dispatchEvent(makeKeyEvent('u'));
        expect(upcomingHandler).toHaveBeenCalledTimes(1);
    });

    it('all view shortcuts work', () => {
        const listHandler = vi.fn();
        const boardHandler = vi.fn();
        const calendarHandler = vi.fn();
        
        manager.onVSequence('l', listHandler);
        manager.onVSequence('b', boardHandler);
        manager.onVSequence('c', calendarHandler);

        // List view
        window.dispatchEvent(makeKeyEvent('v'));
        window.dispatchEvent(makeKeyEvent('l'));
        expect(listHandler).toHaveBeenCalledTimes(1);

        // Board view
        window.dispatchEvent(makeKeyEvent('v'));
        window.dispatchEvent(makeKeyEvent('b'));
        expect(boardHandler).toHaveBeenCalledTimes(1);

        // Calendar view
        window.dispatchEvent(makeKeyEvent('v'));
        window.dispatchEvent(makeKeyEvent('c'));
        expect(calendarHandler).toHaveBeenCalledTimes(1);
    });

    it('all creation shortcuts work', () => {
        const projectHandler = vi.fn();
        const groupHandler = vi.fn();
        
        manager.onCSequence('p', projectHandler);
        manager.onCSequence('g', groupHandler);

        // Create project
        window.dispatchEvent(makeKeyEvent('c'));
        window.dispatchEvent(makeKeyEvent('p'));
        expect(projectHandler).toHaveBeenCalledTimes(1);

        // Create group
        window.dispatchEvent(makeKeyEvent('c'));
        window.dispatchEvent(makeKeyEvent('g'));
        expect(groupHandler).toHaveBeenCalledTimes(1);
    });

    it('all single-key shortcuts work', () => {
        const qHandler = vi.fn();
        const questionHandler = vi.fn();
        const mHandler = vi.fn();
        const hHandler = vi.fn();
        
        manager.on('q', qHandler);
        manager.on('?', questionHandler);
        manager.on('m', mHandler);
        manager.on('h', hHandler);

        window.dispatchEvent(makeKeyEvent('q'));
        expect(qHandler).toHaveBeenCalledTimes(1);

        window.dispatchEvent(makeKeyEvent('?'));
        expect(questionHandler).toHaveBeenCalledTimes(1);

        window.dispatchEvent(makeKeyEvent('m'));
        expect(mHandler).toHaveBeenCalledTimes(1);

        window.dispatchEvent(makeKeyEvent('h'));
        expect(hHandler).toHaveBeenCalledTimes(1);
    });

    it('undo/redo shortcuts work', () => {
        const undoHandler = vi.fn();
        const redoHandler = vi.fn();
        
        manager.onModifier('z', undoHandler);
        manager.onModifier('y', redoHandler);

        // Undo with Cmd+Z
        window.dispatchEvent(makeKeyEvent('z', { metaKey: true }));
        expect(undoHandler).toHaveBeenCalledTimes(1);

        // Redo with Cmd+Y
        window.dispatchEvent(makeKeyEvent('y', { metaKey: true }));
        expect(redoHandler).toHaveBeenCalledTimes(1);

        // Also works with Ctrl
        window.dispatchEvent(makeKeyEvent('z', { ctrlKey: true }));
        expect(undoHandler).toHaveBeenCalledTimes(2);

        window.dispatchEvent(makeKeyEvent('y', { ctrlKey: true }));
        expect(redoHandler).toHaveBeenCalledTimes(2);
    });
});
