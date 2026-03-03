// @vitest-environment jsdom
/**
 * Tests for task and project addition in the WebAdapter (localStorage-only web environment).
 * These cover the real persistence path used in `npm run dev` via `WebAdapter`.
 */

import { describe, it, expect, beforeEach, vi } from 'vitest';

// --- Mock localStorage (already available in JSDOM, but reset between tests) ---

describe('WebAdapter — task addition', () => {
    beforeEach(() => {
        localStorage.clear();
    });

    it('persists a new task to localStorage', async () => {
        const { activeAdapter } = await import('./Adapter');

        const task = {
            id: 'task-001',
            title: 'Buy milk',
            isChecked: false,
            priority: 4,
            isRecurring: false,
            kanbanOrder: 0,
            createdDate: new Date('2026-01-01'),
            attachments: [],
            updatedAt: new Date('2026-01-01'),
        } as any;

        await activeAdapter.saveTask(task);

        const stored = JSON.parse(localStorage.getItem('todolist_tasks_v1') ?? '[]');
        expect(stored).toHaveLength(1);
        expect(stored[0].id).toBe('task-001');
        expect(stored[0].title).toBe('Buy milk');
    });

    it('getTasks returns the task that was saved', async () => {
        const { activeAdapter } = await import('./Adapter');

        const task = {
            id: 'task-002',
            title: 'Walk the dog',
            isChecked: false,
            priority: 2,
            isRecurring: false,
            kanbanOrder: 0,
            createdDate: new Date(),
            attachments: [],
            updatedAt: new Date(),
        } as any;

        await activeAdapter.saveTask(task);
        const tasks = await activeAdapter.getTasks();

        expect(tasks.length).toBeGreaterThanOrEqual(1);
        const found = tasks.find(t => t.id === 'task-002');
        expect(found).toBeDefined();
        expect(found?.title).toBe('Walk the dog');
    });

    it('updates an existing task without duplicating it', async () => {
        const { activeAdapter } = await import('./Adapter');

        const task = {
            id: 'task-003',
            title: 'Original title',
            isChecked: false,
            priority: 4,
            isRecurring: false,
            kanbanOrder: 0,
            createdDate: new Date(),
            attachments: [],
            updatedAt: new Date(),
        } as any;

        await activeAdapter.saveTask(task);
        await activeAdapter.saveTask({ ...task, title: 'Updated title', isChecked: true });

        const tasks = await activeAdapter.getTasks();
        const matches = tasks.filter(t => t.id === 'task-003');
        expect(matches).toHaveLength(1); // not duplicated
        expect(matches[0].title).toBe('Updated title');
        expect(matches[0].isChecked).toBe(true);
    });

    it('deletes a task from localStorage', async () => {
        const { activeAdapter } = await import('./Adapter');

        const task = {
            id: 'task-004',
            title: 'Delete me',
            isChecked: false,
            priority: 4,
            isRecurring: false,
            kanbanOrder: 0,
            createdDate: new Date(),
            attachments: [],
            updatedAt: new Date(),
        } as any;

        await activeAdapter.saveTask(task);
        await activeAdapter.deleteTask('task-004');

        const tasks = await activeAdapter.getTasks();
        expect(tasks.find(t => t.id === 'task-004')).toBeUndefined();
    });

    it('saves multiple tasks and retrieves all of them', async () => {
        const { activeAdapter } = await import('./Adapter');

        const base = {
            isChecked: false, priority: 4, isRecurring: false,
            kanbanOrder: 0, createdDate: new Date(), attachments: [], updatedAt: new Date()
        } as any;

        await activeAdapter.saveTask({ ...base, id: 'multi-1', title: 'Task A' });
        await activeAdapter.saveTask({ ...base, id: 'multi-2', title: 'Task B' });
        await activeAdapter.saveTask({ ...base, id: 'multi-3', title: 'Task C' });

        const tasks = await activeAdapter.getTasks();
        const ids = tasks.map(t => t.id);
        expect(ids).toContain('multi-1');
        expect(ids).toContain('multi-2');
        expect(ids).toContain('multi-3');
    });
});

describe('WebAdapter — project addition', () => {
    beforeEach(() => {
        localStorage.clear();
    });

    it('persists a new project to localStorage', async () => {
        const { activeAdapter } = await import('./Adapter');

        const project = {
            id: 'proj-001',
            name: 'Work Tasks',
            color: '#db4035',
            viewStyle: 'list' as const,
            isFavorite: false,
            updatedAt: new Date('2026-01-10'),
        };

        await activeAdapter.saveProject(project);

        const stored = JSON.parse(localStorage.getItem('todolist_projects_v1') ?? '[]');
        // Filter out default inbox project if present
        const saved = stored.find((p: any) => p.id === 'proj-001');
        expect(saved).toBeDefined();
        expect(saved.name).toBe('Work Tasks');
        expect(saved.color).toBe('#db4035');
    });

    it('getProjects returns the project that was saved', async () => {
        const { activeAdapter } = await import('./Adapter');

        await activeAdapter.saveProject({
            id: 'proj-002',
            name: 'Personal',
            color: '#299438',
            viewStyle: 'list',
            isFavorite: true,
            updatedAt: new Date(),
        });

        const projects = await activeAdapter.getProjects();
        const found = projects.find(p => p.id === 'proj-002');
        expect(found).toBeDefined();
        expect(found?.name).toBe('Personal');
        expect(found?.isFavorite).toBe(true);
    });

    it('updates existing project without duplicating it', async () => {
        const { activeAdapter } = await import('./Adapter');

        const proj = {
            id: 'proj-003', name: 'Old Name', color: '#808080',
            viewStyle: 'list' as const, isFavorite: false, updatedAt: new Date()
        };
        await activeAdapter.saveProject(proj);
        await activeAdapter.saveProject({ ...proj, name: 'New Name', color: '#4073ff' });

        const projects = await activeAdapter.getProjects();
        const matches = projects.filter(p => p.id === 'proj-003');
        expect(matches).toHaveLength(1);
        expect(matches[0].name).toBe('New Name');
        expect(matches[0].color).toBe('#4073ff');
    });
});

describe('WebAdapter — ActionLog persistence', () => {
    beforeEach(() => {
        localStorage.clear();
    });

    it('logs a completion action and retrieves it', async () => {
        const { activeAdapter } = await import('./Adapter');

        const log = await activeAdapter.logAction({
            taskId: 'task-x',
            actionType: 'completed',
            projectId: 'proj-y',
        });

        expect(log.id).toBeDefined();
        expect(log.timestamp).toBeDefined();
        expect(log.actionType).toBe('completed');

        const logs = await activeAdapter.getActionLogs();
        expect(logs.find(l => l.id === log.id)).toBeDefined();
    });

    it('keeps at most 500 log entries to prevent storage bloat', async () => {
        const { activeAdapter } = await import('./Adapter');

        // Pre-fill with 510 entries directly
        const existing = Array.from({ length: 510 }, (_, i) => ({
            id: `log-${i}`, taskId: 't', actionType: 'completed', timestamp: new Date()
        }));
        localStorage.setItem('todolist_action_logs_v1', JSON.stringify(existing));

        await activeAdapter.logAction({ taskId: 'new-task', actionType: 'created' });

        const stored = JSON.parse(localStorage.getItem('todolist_action_logs_v1') ?? '[]');
        expect(stored.length).toBeLessThanOrEqual(500);
    });
});

describe('WebAdapter — web environment isolation', () => {
    it('uses WebAdapter (localStorage) when webkit bridge is absent', async () => {
        // In JSDOM, window.webkit is undefined → WebAdapter should be selected
        expect((window as any).webkit).toBeUndefined();

        const { activeAdapter } = await import('./Adapter');
        // WebAdapter exposes the localStorage key logic — getTasks reads from localStorage
        localStorage.setItem('todolist_tasks_v1', JSON.stringify([
            {
                id: 'isolation-test', title: 'Test task', isChecked: false, priority: 4,
                isRecurring: false, kanbanOrder: 0, createdDate: new Date(), attachments: [], updatedAt: new Date()
            }
        ]));

        const tasks = await activeAdapter.getTasks();
        expect(tasks.find(t => t.id === 'isolation-test')).toBeDefined();
    });
});
