// @vitest-environment jsdom
import { describe, it, expect, beforeEach, vi } from 'vitest';

// The WebAdapter uses localStorage — jsdom provides it.
// We need to import after setting up the environment.
import { activeAdapter } from '../../services/Adapter';

const makeTask = (overrides: Partial<any> = {}) => ({
    id: crypto.randomUUID(),
    title: 'Test Task',
    isChecked: false,
    priority: 4,
    isRecurring: false,
    kanbanOrder: 0,
    createdDate: new Date(),
    attachments: [],
    updatedAt: new Date(),
    hlc_timestamp: '0:0:test',
    ...overrides
});

const makeProject = (overrides: Partial<any> = {}) => ({
    id: crypto.randomUUID(),
    name: 'Test Project',
    color: '#ff0000',
    viewStyle: 'list' as const,
    isFavorite: false,
    updatedAt: new Date(),
    hlc_timestamp: '0:0:test',
    ...overrides
});

const makeSection = (overrides: Partial<any> = {}) => ({
    id: crypto.randomUUID(),
    projectId: 'test-project',
    name: 'Test Section',
    sortOrder: 0,
    updatedAt: new Date(),
    hlc_timestamp: '0:0:test',
    ...overrides
});

describe('WebAdapter', () => {
    beforeEach(() => {
        localStorage.clear();
    });

    // ────────────────────────── Tasks ──────────────────────────
    describe('getTasks() / saveTask()', () => {
        it('returns empty array when no tasks saved', async () => {
            const tasks = await activeAdapter.getTasks();
            expect(tasks).toEqual([]);
        });

        it('saves and retrieves a task', async () => {
            const task = makeTask({ title: 'Hello world' });
            await activeAdapter.saveTask(task);
            const tasks = await activeAdapter.getTasks();
            expect(tasks.some(t => t.id === task.id)).toBe(true);
        });

        it('updates an existing task on re-save', async () => {
            const task = makeTask();
            await activeAdapter.saveTask(task);
            await activeAdapter.saveTask({ ...task, title: 'Updated title' });

            const tasks = await activeAdapter.getTasks();
            const found = tasks.find(t => t.id === task.id);
            expect(found?.title).toBe('Updated title');
            // Should not duplicate
            expect(tasks.filter(t => t.id === task.id)).toHaveLength(1);
        });

        it('saves multiple tasks', async () => {
            const t1 = makeTask({ title: 'Task 1' });
            const t2 = makeTask({ title: 'Task 2' });
            const t3 = makeTask({ title: 'Task 3' });
            await activeAdapter.saveTask(t1);
            await activeAdapter.saveTask(t2);
            await activeAdapter.saveTask(t3);
            const tasks = await activeAdapter.getTasks();
            expect(tasks.length).toBeGreaterThanOrEqual(3);
        });
    });

    describe('deleteTask()', () => {
        it('removes a task by id', async () => {
            const task = makeTask();
            await activeAdapter.saveTask(task);
            await activeAdapter.deleteTask(task.id);
            const tasks = await activeAdapter.getTasks();
            expect(tasks.find(t => t.id === task.id)).toBeUndefined();
        });

        it('does not crash when deleting non-existent task', async () => {
            await expect(activeAdapter.deleteTask('non-existent-id')).resolves.not.toThrow();
        });
    });

    // ────────────────────────── Projects ──────────────────────────
    describe('getProjects() / saveProject()', () => {
        it('returns at least the default Inbox project', async () => {
            const projects = await activeAdapter.getProjects();
            expect(projects.length).toBeGreaterThanOrEqual(1);
        });

        it('saves and retrieves a project', async () => {
            const project = makeProject({ name: 'My Custom Project' });
            await activeAdapter.saveProject(project);
            const projects = await activeAdapter.getProjects();
            expect(projects.some(p => p.id === project.id)).toBe(true);
        });

        it('updates an existing project', async () => {
            const project = makeProject();
            await activeAdapter.saveProject(project);
            await activeAdapter.saveProject({ ...project, name: 'Renamed' });
            const projects = await activeAdapter.getProjects();
            const found = projects.find(p => p.id === project.id);
            expect(found?.name).toBe('Renamed');
        });
    });

    // ────────────────────────── Sections ──────────────────────────
    describe('getSections() / saveSection()', () => {
        it('returns empty array when no sections', async () => {
            const sections = await activeAdapter.getSections();
            expect(sections).toEqual([]);
        });

        it('saves and retrieves a section', async () => {
            const section = makeSection({ name: 'My Section' });
            await activeAdapter.saveSection(section);
            const sections = await activeAdapter.getSections();
            expect(sections.some(s => s.id === section.id)).toBe(true);
        });
    });

    // ────────────────────────── Action Logs ──────────────────────────
    describe('logAction() / getActionLogs()', () => {
        it('returns empty array initially', async () => {
            const logs = await activeAdapter.getActionLogs();
            expect(logs).toEqual([]);
        });

        it('logs a completed action', async () => {
            await activeAdapter.logAction({ taskId: 'task-1', actionType: 'completed' });
            const logs = await activeAdapter.getActionLogs();
            expect(logs.length).toBe(1);
            expect(logs[0].actionType).toBe('completed');
            expect(logs[0].taskId).toBe('task-1');
            expect(logs[0].id).toBeDefined();
            expect(logs[0].timestamp).toBeDefined();
        });

        it('logs an uncompleted action', async () => {
            await activeAdapter.logAction({ taskId: 'task-1', actionType: 'uncompleted' });
            const logs = await activeAdapter.getActionLogs();
            expect(logs[0].actionType).toBe('uncompleted');
        });

        it('accumulates multiple logs', async () => {
            await activeAdapter.logAction({ taskId: 't1', actionType: 'completed' });
            await activeAdapter.logAction({ taskId: 't2', actionType: 'completed' });
            await activeAdapter.logAction({ taskId: 't3', actionType: 'uncompleted' });
            const logs = await activeAdapter.getActionLogs();
            expect(logs.length).toBe(3);
        });

        it('trims logs to 500 entries', async () => {
            for (let i = 0; i < 600; i++) {
                await activeAdapter.logAction({ taskId: `t${i}`, actionType: 'completed' });
            }
            const logs = await activeAdapter.getActionLogs();
            expect(logs.length).toBe(500);
        });
    });

    // ────────────────────────── Project Groups ──────────────────────────
    describe('getProjectGroups() / saveProjectGroup()', () => {
        it('returns empty array initially', async () => {
            const groups = await activeAdapter.getProjectGroups();
            expect(groups).toEqual([]);
        });

        it('saves and retrieves a project group', async () => {
            const group = {
                id: crypto.randomUUID(),
                name: 'Work',
                isCollapsed: false,
                sortOrder: 0,
                updatedAt: new Date(),
                hlc_timestamp: '0:0:test'
            };
            await activeAdapter.saveProjectGroup(group);
            const groups = await activeAdapter.getProjectGroups();
            expect(groups.some(g => g.id === group.id)).toBe(true);
        });
    });
});
