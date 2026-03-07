/**
 * HistoryManager - Undo/Redo functionality for task operations
 * Tracks state changes and allows reverting/reapplying them
 */

import type { TodoItem } from './types';

export type HistoryAction = 'create' | 'update' | 'delete' | 'toggle';

export interface HistoryEntry {
    action: HistoryAction;
    taskId: string;
    previousState: Partial<TodoItem> | null;
    newState: Partial<TodoItem> | null;
    timestamp: number;
}

export class HistoryManager {
    private undoStack: HistoryEntry[] = [];
    private redoStack: HistoryEntry[] = [];
    private maxSize: number = 100; // Maximum history entries to keep
    private enabled: boolean = true;

    constructor(maxSize: number = 100) {
        this.maxSize = maxSize;
    }

    /**
     * Record a state change for undo/redo
     */
    record(action: HistoryAction, taskId: string, previousState: Partial<TodoItem> | null, newState: Partial<TodoItem> | null) {
        if (!this.enabled) return;

        const entry: HistoryEntry = {
            action,
            taskId,
            previousState,
            newState,
            timestamp: Date.now()
        };

        this.undoStack.push(entry);

        // Clear redo stack when new action is performed
        this.redoStack = [];

        // Trim stack if too large
        if (this.undoStack.length > this.maxSize) {
            this.undoStack.shift();
        }
    }

    /**
     * Check if undo is available
     */
    canUndo(): boolean {
        return this.undoStack.length > 0;
    }

    /**
     * Check if redo is available
     */
    canRedo(): boolean {
        return this.redoStack.length > 0;
    }

    /**
     * Get the last undo entry without removing it
     */
    peekUndo(): HistoryEntry | null {
        return this.undoStack.length > 0 ? this.undoStack[this.undoStack.length - 1] : null;
    }

    /**
     * Get the last redo entry without removing it
     */
    peekRedo(): HistoryEntry | null {
        return this.redoStack.length > 0 ? this.redoStack[this.redoStack.length - 1] : null;
    }

    /**
     * Undo the last action
     * Returns the entry that was undone, or null if nothing to undo
     */
    undo(): HistoryEntry | null {
        const entry = this.undoStack.pop();
        if (!entry) return null;

        this.redoStack.push(entry);
        return entry;
    }

    /**
     * Redo the last undone action
     * Returns the entry that was redone, or null if nothing to redo
     */
    redo(): HistoryEntry | null {
        const entry = this.redoStack.pop();
        if (!entry) return null;

        this.undoStack.push(entry);
        return entry;
    }

    /**
     * Clear all history
     */
    clear() {
        this.undoStack = [];
        this.redoStack = [];
    }

    /**
     * Enable or disable history recording
     */
    setEnabled(enabled: boolean) {
        this.enabled = enabled;
    }

    /**
     * Check if history is enabled
     */
    isEnabled(): boolean {
        return this.enabled;
    }

    /**
     * Get the current undo stack size
     */
    getUndoStackSize(): number {
        return this.undoStack.length;
    }

    /**
     * Get the current redo stack size
     */
    getRedoStackSize(): number {
        return this.redoStack.length;
    }

    /**
     * Get all undo entries (for debugging)
     */
    getUndoStack(): HistoryEntry[] {
        return [...this.undoStack];
    }

    /**
     * Get all redo entries (for debugging)
     */
    getRedoStack(): HistoryEntry[] {
        return [...this.redoStack];
    }
}

// Singleton export
export const historyManager = new HistoryManager();
