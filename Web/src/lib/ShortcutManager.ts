/**
 * ShortcutManager — Composed keyboard shortcuts (e.g., g+i, v+l, c+p).
 */

type ShortcutHandler = (e: KeyboardEvent) => void;

interface ShortcutMap {
    [key: string]: ShortcutHandler;
}

class ShortcutManager {
    private singleHandlers: ShortcutMap = {};
    private sequenceHandlers: { [prefix: string]: ShortcutMap } = {};
    private pendingPrefix: string | null = null;
    private sequenceTimeout: ReturnType<typeof setTimeout> | null = null;
    private enabled = true;
    private initialized = false;

    constructor() {
        this.handleKeyDown = this.handleKeyDown.bind(this);
    }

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

        if (this.pendingPrefix) {
            if (this.sequenceTimeout) clearTimeout(this.sequenceTimeout);
            const prefix = this.pendingPrefix;
            this.pendingPrefix = null;

            const handler = this.sequenceHandlers[prefix]?.[key];
            if (handler) {
                e.preventDefault();
                handler(e);
                return;
            }
            // If no sequence handler, fallback to checking if the prefix was a single handler? 
            // Usually we want to treat the 2nd key as a new start if it's not a valid sequence.
        }

        // Check if this key is a prefix for any sequence
        if (this.sequenceHandlers[key]) {
            this.pendingPrefix = key;
            this.sequenceTimeout = setTimeout(() => {
                this.pendingPrefix = null;
            }, 800);
            return;
        }

        // Otherwise handle as single key
        const handler = this.singleHandlers[key];
        if (handler) {
            e.preventDefault();
            handler(e);
        }
    }

    on(key: string, handler: ShortcutHandler) {
        this.singleHandlers[key.toLowerCase()] = handler;
        return this;
    }

    onSequence(prefix: string, key: string, handler: ShortcutHandler) {
        const p = prefix.toLowerCase();
        if (!this.sequenceHandlers[p]) this.sequenceHandlers[p] = {};
        this.sequenceHandlers[p][key.toLowerCase()] = handler;
        return this;
    }

    // Compatibility methods
    onGSequence(key: string, handler: ShortcutHandler) {
        return this.onSequence('g', key, handler);
    }

    onVSequence(key: string, handler: ShortcutHandler) {
        return this.onSequence('v', key, handler);
    }

    onCSequence(key: string, handler: ShortcutHandler) {
        return this.onSequence('c', key, handler);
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
