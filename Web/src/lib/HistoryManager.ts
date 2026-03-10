/**
 * HistoryManager - Undo/Redo functionality for all app operations
 * Tracks state changes and allows reverting/reapplying them
 */

import type { TodoItem, Project, ProjectGroup, Section, CustomField } from './types';

export type HistoryAction = 
    | 'toggle'
    | 'create'
    | 'delete'
    | 'update'
    | 'bulkComplete'
    | 'bulkDelete'
    | 'bulkMove'
    | 'moveTask'
    | 'createProject'
    | 'deleteProject'
    | 'moveProject'
    | 'createProjectGroup'
    | 'deleteProjectGroup'
    | 'reorderProjectGroup'
    | 'reorderProject'
    | 'createSection'
    | 'deleteSection';

export interface HistoryEntry {
    action: HistoryAction;
    taskId?: string;
    taskIds?: string[]; // For bulk actions
    projectId?: string;
    projectIds?: string[];
    projectGroupId?: string;
    sectionId?: string;
    previousState: Partial<TodoItem> | Partial<Project> | Partial<ProjectGroup> | Partial<Section> | any | null;
    newState: Partial<TodoItem> | Partial<Project> | Partial<ProjectGroup> | Partial<Section> | any | null;
    timestamp: number;
    metadata?: {
        sourceProjectId?: string;
        targetProjectId?: string;
        sourceGroupId?: string;
        targetGroupId?: string;
        action?: string;
    };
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
    record(
        action: HistoryAction, 
        taskId?: string, 
        previousState?: any | null, 
        newState?: any | null,
        projectId?: string,
        taskIds?: string[],
        metadata?: { sourceProjectId?: string; targetProjectId?: string; sourceGroupId?: string; targetGroupId?: string; action?: string }
    ) {
        if (!this.enabled) return;

        const entry: HistoryEntry = {
            action,
            taskId,
            taskIds,
            projectId,
            previousState,
            newState,
            timestamp: Date.now(),
            metadata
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
