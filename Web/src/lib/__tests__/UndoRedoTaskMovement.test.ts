import { describe, it, expect, beforeEach } from 'vitest';
import { HistoryManager } from '../HistoryManager';
import type { TodoItem } from '../types';

/**
 * Unit tests for undo/redo of task movement between projects
 */
describe('Undo/Redo - Task Movement Between Projects', () => {
    let historyManager: HistoryManager;
    let tasks: TodoItem[];

    beforeEach(() => {
        historyManager = new HistoryManager();
        tasks = [
            {
                id: 'task-a',
                title: 'Task A',
                isChecked: false,
                priority: 2,
                isRecurring: false,
                projectId: 'school',
                sectionId: 'section-1',
                createdDate: new Date(),
                updatedAt: new Date(),
                kanbanOrder: 1,
                attachments: []
            },
            {
                id: 'task-b',
                title: 'Task B',
                isChecked: false,
                priority: 2,
                isRecurring: false,
                projectId: 'art',
                sectionId: undefined,
                createdDate: new Date(),
                updatedAt: new Date(),
                kanbanOrder: 2,
                attachments: []
            }
        ];
    });

    describe('Moving task from one project to another', () => {
        it('should record move task action with correct previous state', () => {
            const taskId = 'task-a';
            const oldProjectId = 'school';
            const oldSectionId = 'section-1';
            const newProjectId = 'art';

            // Simulate moving task
            historyManager.record('moveTask', taskId, 
                { projectId: oldProjectId, sectionId: oldSectionId }, 
                { projectId: newProjectId, sectionId: undefined }, 
                undefined, 
                undefined, 
                {
                    sourceProjectId: oldProjectId,
                    targetProjectId: newProjectId
                }
            );

            const entry = historyManager.peekUndo();
            expect(entry).toBeDefined();
            expect(entry?.action).toBe('moveTask');
            expect(entry?.taskId).toBe(taskId);
            expect(entry?.previousState?.projectId).toBe(oldProjectId);
            expect(entry?.previousState?.sectionId).toBe(oldSectionId);
            expect(entry?.newState?.projectId).toBe(newProjectId);
            expect(entry?.metadata?.sourceProjectId).toBe(oldProjectId);
            expect(entry?.metadata?.targetProjectId).toBe(newProjectId);
        });

        it('should undo move task action correctly', () => {
            const taskId = 'task-a';
            const oldProjectId = 'school';
            const oldSectionId = 'section-1';
            const newProjectId = 'art';

            // Record the move
            historyManager.record('moveTask', taskId, 
                { projectId: oldProjectId, sectionId: oldSectionId }, 
                { projectId: newProjectId, sectionId: undefined }, 
                undefined, 
                undefined, 
                {
                    sourceProjectId: oldProjectId,
                    targetProjectId: newProjectId
                }
            );

            // Undo the move
            const entry = historyManager.undo();
            
            expect(entry).toBeDefined();
            expect(entry?.action).toBe('moveTask');
            expect(entry?.metadata?.sourceProjectId).toBe(oldProjectId);
            expect(entry?.previousState?.projectId).toBe(oldProjectId);
            expect(entry?.previousState?.sectionId).toBe(oldSectionId);
        });

        it('should redo move task action correctly', () => {
            const taskId = 'task-a';
            const oldProjectId = 'school';
            const oldSectionId = 'section-1';
            const newProjectId = 'art';

            // Record the move
            historyManager.record('moveTask', taskId, 
                { projectId: oldProjectId, sectionId: oldSectionId }, 
                { projectId: newProjectId, sectionId: undefined }, 
                undefined, 
                undefined, 
                {
                    sourceProjectId: oldProjectId,
                    targetProjectId: newProjectId
                }
            );

            // Undo
            historyManager.undo();
            
            // Redo
            const entry = historyManager.redo();
            
            expect(entry).toBeDefined();
            expect(entry?.action).toBe('moveTask');
            expect(entry?.metadata?.targetProjectId).toBe(newProjectId);
            expect(entry?.newState?.projectId).toBe(newProjectId);
        });

        it('should handle moving task from project to inbox', () => {
            const taskId = 'task-a';
            const oldProjectId = 'school';
            const oldSectionId = 'section-1';
            const newProjectId = 'inbox'; // inbox is represented as undefined

            // Record the move to inbox
            historyManager.record('moveTask', taskId, 
                { projectId: oldProjectId, sectionId: oldSectionId }, 
                { projectId: undefined, sectionId: undefined }, 
                undefined, 
                undefined, 
                {
                    sourceProjectId: oldProjectId,
                    targetProjectId: undefined
                }
            );

            const entry = historyManager.peekUndo();
            expect(entry?.previousState?.projectId).toBe(oldProjectId);
            expect(entry?.newState?.projectId).toBeUndefined();
            expect(entry?.metadata?.sourceProjectId).toBe(oldProjectId);
            expect(entry?.metadata?.targetProjectId).toBeUndefined();
        });

        it('should handle moving task from inbox to project', () => {
            const taskId = 'task-a';
            const oldProjectId = undefined; // inbox
            const oldSectionId = undefined;
            const newProjectId = 'art';

            // Record the move from inbox
            historyManager.record('moveTask', taskId, 
                { projectId: oldProjectId, sectionId: oldSectionId }, 
                { projectId: newProjectId, sectionId: undefined }, 
                undefined, 
                undefined, 
                {
                    sourceProjectId: oldProjectId,
                    targetProjectId: newProjectId
                }
            );

            const entry = historyManager.peekUndo();
            expect(entry?.previousState?.projectId).toBeUndefined();
            expect(entry?.newState?.projectId).toBe(newProjectId);
            expect(entry?.metadata?.sourceProjectId).toBeUndefined();
            expect(entry?.metadata?.targetProjectId).toBe(newProjectId);
        });

        it('should handle multiple consecutive moves', () => {
            const taskId = 'task-a';

            // Move from school to art
            historyManager.record('moveTask', taskId, 
                { projectId: 'school', sectionId: 'section-1' }, 
                { projectId: 'art', sectionId: undefined }, 
                undefined, undefined, 
                { sourceProjectId: 'school', targetProjectId: 'art' }
            );

            // Move from art to music
            historyManager.record('moveTask', taskId, 
                { projectId: 'art', sectionId: undefined }, 
                { projectId: 'music', sectionId: undefined }, 
                undefined, undefined, 
                { sourceProjectId: 'art', targetProjectId: 'music' }
            );

            // Move from music to science
            historyManager.record('moveTask', taskId, 
                { projectId: 'music', sectionId: undefined }, 
                { projectId: 'science', sectionId: undefined }, 
                undefined, undefined, 
                { sourceProjectId: 'music', targetProjectId: 'science' }
            );

            // Should be able to undo back to music
            const undo1 = historyManager.undo();
            expect(undo1?.metadata?.sourceProjectId).toBe('music');
            expect(undo1?.metadata?.targetProjectId).toBe('science');

            // Undo back to art
            const undo2 = historyManager.undo();
            expect(undo2?.metadata?.sourceProjectId).toBe('art');
            expect(undo2?.metadata?.targetProjectId).toBe('music');

            // Undo back to school
            const undo3 = historyManager.undo();
            expect(undo3?.metadata?.sourceProjectId).toBe('school');
            expect(undo3?.metadata?.targetProjectId).toBe('art');
        });

        it('should clear redo stack when new move is recorded', () => {
            const taskId = 'task-a';

            // Move from school to art
            historyManager.record('moveTask', taskId, 
                { projectId: 'school', sectionId: 'section-1' }, 
                { projectId: 'art', sectionId: undefined }, 
                undefined, undefined, 
                { sourceProjectId: 'school', targetProjectId: 'art' }
            );

            // Undo
            historyManager.undo();
            
            // Should have redo available
            expect(historyManager.canRedo()).toBe(true);

            // Record a different move (school to music instead)
            historyManager.record('moveTask', taskId, 
                { projectId: 'school', sectionId: 'section-1' }, 
                { projectId: 'music', sectionId: undefined }, 
                undefined, undefined, 
                { sourceProjectId: 'school', targetProjectId: 'music' }
            );

            // Redo should be cleared
            expect(historyManager.canRedo()).toBe(false);
        });

        it('should preserve section information when moving', () => {
            const taskId = 'task-a';
            const oldProjectId = 'school';
            const oldSectionId = 'section-1';
            const newProjectId = 'art';

            historyManager.record('moveTask', taskId, 
                { projectId: oldProjectId, sectionId: oldSectionId }, 
                { projectId: newProjectId, sectionId: undefined }, 
                undefined, undefined, 
                {
                    sourceProjectId: oldProjectId,
                    targetProjectId: newProjectId
                }
            );

            const entry = historyManager.peekUndo();
            
            // Section should be recorded in previous state
            expect(entry?.previousState?.sectionId).toBe(oldSectionId);
            
            // Section should be undefined in new state (cleared when moving)
            expect(entry?.newState?.sectionId).toBeUndefined();
        });

        it('should handle task with no section', () => {
            const taskId = 'task-b';
            const oldProjectId = 'art';
            const oldSectionId = undefined;
            const newProjectId = 'music';

            historyManager.record('moveTask', taskId, 
                { projectId: oldProjectId, sectionId: oldSectionId }, 
                { projectId: newProjectId, sectionId: undefined }, 
                undefined, undefined, 
                {
                    sourceProjectId: oldProjectId,
                    targetProjectId: newProjectId
                }
            );

            const entry = historyManager.peekUndo();
            
            expect(entry?.previousState?.projectId).toBe(oldProjectId);
            expect(entry?.previousState?.sectionId).toBeUndefined();
            expect(entry?.metadata?.sourceProjectId).toBe(oldProjectId);
        });

        it('should maintain history stack size limit', () => {
            const taskId = 'task-a';
            const maxSize = 100;
            const limitedHistoryManager = new HistoryManager(maxSize);

            // Record more than max moves
            for (let i = 0; i < 150; i++) {
                limitedHistoryManager.record('moveTask', taskId, 
                    { projectId: `project-${i}`, sectionId: undefined }, 
                    { projectId: `project-${i + 1}`, sectionId: undefined }, 
                    undefined, undefined, 
                    { sourceProjectId: `project-${i}`, targetProjectId: `project-${i + 1}` }
                );
            }

            // Stack should be trimmed to max size
            expect(limitedHistoryManager.getUndoStackSize()).toBeLessThanOrEqual(maxSize);
        });
    });

    describe('Edge cases', () => {
        it('should handle moving task to same project (no-op)', () => {
            const taskId = 'task-a';
            const projectId = 'school';
            const sectionId = 'section-1';

            // This shouldn't really happen in practice, but should be handled
            historyManager.record('moveTask', taskId, 
                { projectId, sectionId }, 
                { projectId, sectionId }, 
                undefined, undefined, 
                { sourceProjectId: projectId, targetProjectId: projectId }
            );

            const entry = historyManager.peekUndo();
            expect(entry?.action).toBe('moveTask');
            expect(entry?.metadata?.sourceProjectId).toBe(projectId);
            expect(entry?.metadata?.targetProjectId).toBe(projectId);
        });

        it('should handle undefined task ID gracefully', () => {
            historyManager.record('moveTask', undefined, 
                { projectId: 'school', sectionId: 'section-1' }, 
                { projectId: 'art', sectionId: undefined }, 
                undefined, undefined, 
                { sourceProjectId: 'school', targetProjectId: 'art' }
            );

            const entry = historyManager.peekUndo();
            expect(entry?.action).toBe('moveTask');
            expect(entry?.taskId).toBeUndefined();
        });

        it('should handle null/undefined in metadata', () => {
            historyManager.record('moveTask', 'task-a', 
                { projectId: 'school', sectionId: 'section-1' }, 
                { projectId: 'art', sectionId: undefined }, 
                undefined, undefined, 
                undefined // No metadata
            );

            const entry = historyManager.peekUndo();
            expect(entry?.action).toBe('moveTask');
            expect(entry?.metadata).toBeUndefined();
        });
    });
});
