/**
 * ShortcutManager — Composed keyboard shortcuts (e.g., g+i, v+l, c+p).
 * Also handles Cmd/Ctrl+Z (undo) and Cmd/Ctrl+Y (redo).
 */

type ShortcutHandler = (e: KeyboardEvent) => void;

interface ShortcutMap {
    [key: string]: ShortcutHandler;
}

interface ModifierShortcut {
    key: string;
    handler: ShortcutHandler;
    requiresCmdOrCtrl: boolean;
    requiresShift?: boolean;
}

class ShortcutManager {
    private singleHandlers: ShortcutMap = {};
    private sequenceHandlers: { [prefix: string]: ShortcutMap } = {};
    private modifierHandlers: ModifierShortcut[] = [];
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
        if (!this.enabled) return;

        const key = e.key.toLowerCase();

        // Check for Cmd/Ctrl+Z (undo) and Cmd/Ctrl+Y (redo)
        // Also check for Cmd/Ctrl+Shift+Z (redo) and Cmd/Ctrl+Shift+Y (redo alternative)
        // These work even in input fields for better UX
        if (e.metaKey || e.ctrlKey) {
            if (!e.altKey) { // Don't trigger if Alt is also pressed
                const hasShift = e.shiftKey;
                const modifierHandler = this.modifierHandlers.find(h =>
                    h.key === key && h.requiresCmdOrCtrl && (h.requiresShift === hasShift || h.requiresShift === undefined)
                );
                if (modifierHandler) {
                    e.preventDefault();
                    modifierHandler.handler(e);
                    return;
                }
            }
            return; // Don't process other shortcuts with modifiers
        }

        // Tab key always works (for input focus navigation)
        if (key === 'tab' && !e.shiftKey) {
            const tabHandler = this.singleHandlers['tab'];
            if (tabHandler) {
                e.preventDefault();
                tabHandler(e);
                return;
            }
        }

        // Don't process single-key shortcuts while typing (but modifiers and tab work)
        if (this.isTypingTarget(e)) return;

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

    /**
     * Register a shortcut that requires Cmd/Ctrl (e.g., Cmd+Z for undo)
     */
    onModifier(key: string, handler: ShortcutHandler, requiresShift: boolean = false) {
        this.modifierHandlers.push({
            key: key.toLowerCase(),
            handler,
            requiresCmdOrCtrl: true,
            requiresShift
        });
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
