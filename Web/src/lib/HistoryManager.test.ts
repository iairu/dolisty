/**
 * Tests for HistoryManager - Undo/Redo functionality
 */

import { describe, it, expect, beforeEach } from 'vitest';
import { HistoryManager, type HistoryEntry } from './HistoryManager';

describe('HistoryManager', () => {
    let history: HistoryManager;

    beforeEach(() => {
        history = new HistoryManager();
    });

    describe('basic operations', () => {
        it('should record a new history entry', () => {
            history.record('toggle', 'task-1', { isChecked: false }, { isChecked: true });
            
            expect(history.getUndoStackSize()).toBe(1);
            expect(history.canUndo()).toBe(true);
        });

        it('should clear redo stack when new action is recorded', () => {
            history.record('toggle', 'task-1', { isChecked: false }, { isChecked: true });
            history.undo();
            expect(history.getRedoStackSize()).toBe(1);
            
            history.record('toggle', 'task-2', { isChecked: false }, { isChecked: true });
            expect(history.getRedoStackSize()).toBe(0);
        });

        it('should respect max size limit', () => {
            const smallHistory = new HistoryManager(5);
            
            for (let i = 0; i < 10; i++) {
                smallHistory.record('toggle', `task-${i}`, { isChecked: false }, { isChecked: true });
            }
            
            expect(smallHistory.getUndoStackSize()).toBe(5);
        });
    });

    describe('undo functionality', () => {
        it('should undo the last action', () => {
            history.record('toggle', 'task-1', { isChecked: false }, { isChecked: true });
            
            const entry = history.undo();
            
            expect(entry).not.toBeNull();
            expect(entry?.action).toBe('toggle');
            expect(entry?.taskId).toBe('task-1');
            expect(history.canUndo()).toBe(false);
            expect(history.canRedo()).toBe(true);
        });

        it('should return null when nothing to undo', () => {
            const entry = history.undo();
            expect(entry).toBeNull();
        });

        it('should move entry to redo stack', () => {
            history.record('toggle', 'task-1', { isChecked: false }, { isChecked: true });
            history.undo();
            
            expect(history.getUndoStackSize()).toBe(0);
            expect(history.getRedoStackSize()).toBe(1);
        });

        it('should peek at undo entry without removing', () => {
            history.record('toggle', 'task-1', { isChecked: false }, { isChecked: true });
            
            const peek1 = history.peekUndo();
            const peek2 = history.peekUndo();
            
            expect(peek1).toEqual(peek2);
            expect(history.getUndoStackSize()).toBe(1);
        });
    });

    describe('redo functionality', () => {
        it('should redo the last undone action', () => {
            history.record('toggle', 'task-1', { isChecked: false }, { isChecked: true });
            history.undo();
            
            const entry = history.redo();
            
            expect(entry).not.toBeNull();
            expect(entry?.action).toBe('toggle');
            expect(entry?.taskId).toBe('task-1');
            expect(history.canRedo()).toBe(false);
            expect(history.canUndo()).toBe(true);
        });

        it('should return null when nothing to redo', () => {
            const entry = history.redo();
            expect(entry).toBeNull();
        });

        it('should move entry back to undo stack', () => {
            history.record('toggle', 'task-1', { isChecked: false }, { isChecked: true });
            history.undo();
            history.redo();
            
            expect(history.getUndoStackSize()).toBe(1);
            expect(history.getRedoStackSize()).toBe(0);
        });

        it('should peek at redo entry without removing', () => {
            history.record('toggle', 'task-1', { isChecked: false }, { isChecked: true });
            history.undo();
            
            const peek1 = history.peekRedo();
            const peek2 = history.peekRedo();
            
            expect(peek1).toEqual(peek2);
            expect(history.getRedoStackSize()).toBe(1);
        });
    });

    describe('multiple operations', () => {
        it('should handle multiple undo/redo operations in order', () => {
            history.record('toggle', 'task-1', { isChecked: false }, { isChecked: true });
            history.record('toggle', 'task-2', { isChecked: false }, { isChecked: true });
            history.record('toggle', 'task-3', { isChecked: false }, { isChecked: true });
            
            // Undo all
            const undo1 = history.undo();
            const undo2 = history.undo();
            const undo3 = history.undo();
            
            expect(undo1?.taskId).toBe('task-3');
            expect(undo2?.taskId).toBe('task-2');
            expect(undo3?.taskId).toBe('task-1');
            
            // Redo all
            const redo1 = history.redo();
            const redo2 = history.redo();
            const redo3 = history.redo();
            
            expect(redo1?.taskId).toBe('task-1');
            expect(redo2?.taskId).toBe('task-2');
            expect(redo3?.taskId).toBe('task-3');
        });

        it('should clear history', () => {
            history.record('toggle', 'task-1', { isChecked: false }, { isChecked: true });
            history.record('toggle', 'task-2', { isChecked: false }, { isChecked: true });
            
            history.clear();
            
            expect(history.getUndoStackSize()).toBe(0);
            expect(history.getRedoStackSize()).toBe(0);
            expect(history.canUndo()).toBe(false);
            expect(history.canRedo()).toBe(false);
        });
    });

    describe('enable/disable', () => {
        it('should not record when disabled', () => {
            history.setEnabled(false);
            history.record('toggle', 'task-1', { isChecked: false }, { isChecked: true });
            
            expect(history.getUndoStackSize()).toBe(0);
        });

        it('should record when re-enabled', () => {
            history.setEnabled(false);
            history.setEnabled(true);
            history.record('toggle', 'task-1', { isChecked: false }, { isChecked: true });
            
            expect(history.getUndoStackSize()).toBe(1);
        });

        it('should check enabled state', () => {
            expect(history.isEnabled()).toBe(true);
            history.setEnabled(false);
            expect(history.isEnabled()).toBe(false);
        });
    });

    describe('different action types', () => {
        it('should handle create action', () => {
            const newTask = { id: 'task-1', title: 'New Task', isChecked: false };
            history.record('create', 'task-1', null, newTask);
            
            const entry = history.peekUndo();
            expect(entry?.action).toBe('create');
            expect(entry?.previousState).toBeNull();
            expect(entry?.newState).toEqual(newTask);
        });

        it('should handle delete action', () => {
            const deletedTask = { id: 'task-1', title: 'Deleted Task', isChecked: false };
            history.record('delete', 'task-1', deletedTask, null);
            
            const entry = history.peekUndo();
            expect(entry?.action).toBe('delete');
            expect(entry?.newState).toBeNull();
        });

        it('should handle update action', () => {
            const previous = { title: 'Old Title', priority: 1 };
            const updated = { title: 'New Title', priority: 2 };
            history.record('update', 'task-1', previous, updated);
            
            const entry = history.peekUndo();
            expect(entry?.action).toBe('update');
            expect(entry?.previousState).toEqual(previous);
            expect(entry?.newState).toEqual(updated);
        });
    });

    describe('entry timestamp', () => {
        it('should record timestamp for each entry', () => {
            const before = Date.now();
            history.record('toggle', 'task-1', { isChecked: false }, { isChecked: true });
            const after = Date.now();
            
            const entry = history.peekUndo();
            expect(entry?.timestamp).toBeGreaterThanOrEqual(before);
            expect(entry?.timestamp).toBeLessThanOrEqual(after);
        });
    });
});
