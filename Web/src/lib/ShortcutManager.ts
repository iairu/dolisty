/**
 * ShortcutManager — Todoist-style composed keyboard shortcuts.
 * 
 * Supports:
 *   - Single-key: 'q' (global quick add), '?' (help modal), 'n' (new task)
 *   - Composed 'g' sequences: 'g' + 'i' → inbox, 'g' + 't' → today, 'g' + 'u' → upcoming, 'g' + 'p' → projects
 */

type ShortcutHandler = () => void;

interface ShortcutMap {
    [key: string]: ShortcutHandler;
}

class ShortcutManager {
    private singleHandlers: ShortcutMap = {};
    private gSequenceHandlers: ShortcutMap = {}; // Handlers for 'g' + X
    private pendingG = false;
    private gTimeout: ReturnType<typeof setTimeout> | null = null;
    private enabled = true;
    private initialized = false;

    constructor() {
        this.handleKeyDown = this.handleKeyDown.bind(this);
        // Lazy: listener attached via init() to avoid JSDOM test issues
    }

    /** Call from onMount to attach listeners. */
    init() {
        if (this.initialized) return;
        this.initialized = true;
        window.addEventListener('keydown', this.handleKeyDown);
    }

    private isTypingTarget(e: KeyboardEvent): boolean {
        const target = e.target as HTMLElement;
        return ['INPUT', 'TEXTAREA', 'SELECT'].includes(target.tagName) ||
            target.isContentEditable;
    }

    private handleKeyDown(e: KeyboardEvent) {
        if (!this.enabled || this.isTypingTarget(e)) return;
        if (e.metaKey || e.ctrlKey || e.altKey) return;

        const key = e.key.toLowerCase();

        if (this.pendingG) {
            // We were waiting for a 'g + X' sequence
            if (this.gTimeout) clearTimeout(this.gTimeout);
            this.pendingG = false;

            const handler = this.gSequenceHandlers[key];
            if (handler) {
                e.preventDefault();
                handler();
            }
            return;
        }

        if (key === 'g') {
            // Start waiting for a sequence
            this.pendingG = true;
            this.gTimeout = setTimeout(() => {
                this.pendingG = false;
            }, 600); // 600ms window to press 2nd key
            return;
        }

        const handler = this.singleHandlers[key];
        if (handler) {
            e.preventDefault();
            handler();
        }
    }

    /** Register a single-key shortcut. */
    on(key: string, handler: ShortcutHandler) {
        this.singleHandlers[key.toLowerCase()] = handler;
        return this;
    }

    /** Register a 'g' + key composed shortcut. */
    onGSequence(key: string, handler: ShortcutHandler) {
        this.gSequenceHandlers[key.toLowerCase()] = handler;
        return this;
    }

    setEnabled(val: boolean) {
        this.enabled = val;
    }

    destroy() {
        window.removeEventListener('keydown', this.handleKeyDown);
        this.initialized = false;
    }
}

export const shortcutManager = new ShortcutManager();
