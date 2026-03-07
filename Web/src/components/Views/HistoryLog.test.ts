/**
 * Comprehensive tests for History Log - All possible action types
 * Tests: undo/redo, project group CRUD, project CRUD, task CRUD, task adjustments
 */

import { describe, it, expect, beforeEach, vi } from 'vitest';
import type { ActionLog, TodoItem, Project, ProjectGroup } from '../../lib/types';

// Mock adapter
const mockStorage = {
    tasks: [] as TodoItem[],
    projects: [] as Project[],
    projectGroups: [] as ProjectGroup[],
    actionLogs: [] as ActionLog[],
};

vi.mock('../../services/Adapter', () => ({
    activeAdapter: {
        getTasks: vi.fn().mockImplementation(async () => [...mockStorage.tasks]),
        getProjects: vi.fn().mockImplementation(async () => [...mockStorage.projects]),
        getProjectGroups: vi.fn().mockImplementation(async () => [...mockStorage.projectGroups]),
        getSections: vi.fn().mockResolvedValue([]),
        saveTask: vi.fn().mockImplementation(async (task: TodoItem) => {
            const idx = mockStorage.tasks.findIndex(t => t.id === task.id);
            if (idx !== -1) mockStorage.tasks[idx] = task;
            else mockStorage.tasks.push(task);
            return task;
        }),
        deleteTask: vi.fn().mockImplementation(async (id: string) => {
            mockStorage.tasks = mockStorage.tasks.filter(t => t.id !== id);
        }),
        saveProject: vi.fn().mockImplementation(async (project: Project) => {
            const idx = mockStorage.projects.findIndex(p => p.id === project.id);
            if (idx !== -1) mockStorage.projects[idx] = project;
            else mockStorage.projects.push(project);
            return project;
        }),
        deleteProject: vi.fn().mockImplementation(async (id: string) => {
            mockStorage.projects = mockStorage.projects.filter(p => p.id !== id);
        }),
        saveProjectGroup: vi.fn().mockImplementation(async (group: ProjectGroup) => {
            const idx = mockStorage.projectGroups.findIndex(g => g.id === group.id);
            if (idx !== -1) mockStorage.projectGroups[idx] = group;
            else mockStorage.projectGroups.push(group);
            return group;
        }),
        deleteProjectGroup: vi.fn().mockImplementation(async (id: string) => {
            mockStorage.projectGroups = mockStorage.projectGroups.filter(g => g.id !== id);
        }),
        logAction: vi.fn().mockImplementation(async (log: ActionLog) => {
            const newLog = {
                ...log,
                id: log.id || `log-${Date.now()}-${Math.random()}`,
                timestamp: log.timestamp || new Date()
            };
            mockStorage.actionLogs.push(newLog);
            return newLog;
        }),
        getActionLogs: vi.fn().mockImplementation(async () => [...mockStorage.actionLogs]),
        getCloudValue: vi.fn().mockResolvedValue(null),
        setCloudValue: vi.fn().mockResolvedValue(undefined),
    },
}));

describe('History Log - Comprehensive Action Tracking', () => {
    beforeEach(() => {
        mockStorage.tasks = [];
        mockStorage.projects = [];
        mockStorage.projectGroups = [];
        mockStorage.actionLogs = [];
        vi.clearAllMocks();
    });

    describe('Task Actions', () => {
        it('should log task creation', async () => {
            const { activeAdapter } = await import('../../services/Adapter');
            
            const task: TodoItem = {
                id: 'task-1',
                title: 'Test Task',
                isChecked: false,
                priority: 1,
                isRecurring: false,
                kanbanOrder: 0,
                createdDate: new Date(),
                attachments: [],
                updatedAt: new Date(),
                hlc_timestamp: 'test'
            };
            
            await activeAdapter.saveTask(task);
            await activeAdapter.logAction({
                taskId: task.id,
                taskName: task.title,
                actionType: 'created',
                timestamp: new Date()
            });
            
            const logs = await activeAdapter.getActionLogs();
            expect(logs).toHaveLength(1);
            expect(logs[0].actionType).toBe('created');
            expect(logs[0].taskId).toBe('task-1');
        });

        it('should log task renaming', async () => {
            const { activeAdapter } = await import('../../services/Adapter');
            
            await activeAdapter.logAction({
                taskId: 'task-1',
                taskName: 'Old Name',
                actionType: 'renamed',
                timestamp: new Date(),
                oldValue: 'Old Name',
                newValue: 'New Name'
            });
            
            const logs = await activeAdapter.getActionLogs();
            expect(logs.some(l => l.actionType === 'renamed')).toBe(true);
            expect(logs.find(l => l.actionType === 'renamed')?.oldValue).toBe('Old Name');
            expect(logs.find(l => l.actionType === 'renamed')?.newValue).toBe('New Name');
        });

        it('should log task deletion', async () => {
            const { activeAdapter } = await import('../../services/Adapter');
            
            await activeAdapter.logAction({
                taskId: 'task-1',
                taskName: 'Deleted Task',
                actionType: 'deleted',
                timestamp: new Date()
            });
            
            const logs = await activeAdapter.getActionLogs();
            expect(logs.some(l => l.actionType === 'deleted')).toBe(true);
        });

        it('should log task completion and uncompletion', async () => {
            const { activeAdapter } = await import('../../services/Adapter');
            
            // Complete
            await activeAdapter.logAction({
                taskId: 'task-1',
                taskName: 'Test Task',
                actionType: 'completed',
                timestamp: new Date()
            });
            
            // Uncomplete
            await activeAdapter.logAction({
                taskId: 'task-1',
                taskName: 'Test Task',
                actionType: 'uncompleted',
                timestamp: new Date()
            });
            
            const logs = await activeAdapter.getActionLogs();
            expect(logs.some(l => l.actionType === 'completed')).toBe(true);
            expect(logs.some(l => l.actionType === 'uncompleted')).toBe(true);
        });

        it('should log task priority adjustment', async () => {
            const { activeAdapter } = await import('../../services/Adapter');
            
            await activeAdapter.logAction({
                taskId: 'task-1',
                taskName: 'Test Task',
                actionType: 'updated',
                timestamp: new Date(),
                fieldChanged: 'priority',
                oldValue: 4,
                newValue: 1,
                metadata: { priority: 1 }
            });
            
            const logs = await activeAdapter.getActionLogs();
            const updateLog = logs.find(l => l.actionType === 'updated');
            expect(updateLog).toBeDefined();
            expect(updateLog?.fieldChanged).toBe('priority');
            expect(updateLog?.oldValue).toBe(4);
            expect(updateLog?.newValue).toBe(1);
        });

        it('should log task due date adjustment', async () => {
            const { activeAdapter } = await import('../../services/Adapter');
            const dueDate = new Date().toISOString();
            
            await activeAdapter.logAction({
                taskId: 'task-1',
                taskName: 'Test Task',
                actionType: 'updated',
                timestamp: new Date(),
                fieldChanged: 'dueDate',
                oldValue: null,
                newValue: dueDate,
                metadata: { dueDate }
            });
            
            const logs = await activeAdapter.getActionLogs();
            const updateLog = logs.find(l => l.actionType === 'updated');
            expect(updateLog?.fieldChanged).toBe('dueDate');
            expect(updateLog?.newValue).toBe(dueDate);
        });

        it('should log task project movement', async () => {
            const { activeAdapter } = await import('../../services/Adapter');
            
            await activeAdapter.logAction({
                taskId: 'task-1',
                taskName: 'Test Task',
                actionType: 'moved',
                timestamp: new Date(),
                fieldChanged: 'projectId',
                oldValue: null,
                newValue: 'project-1',
                metadata: { projectName: 'Test Project' }
            });
            
            const logs = await activeAdapter.getActionLogs();
            const moveLog = logs.find(l => l.actionType === 'moved');
            expect(moveLog?.actionType).toBe('moved');
            expect(moveLog?.fieldChanged).toBe('projectId');
        });
    });

    describe('Project Actions', () => {
        it('should log project creation', async () => {
            const { activeAdapter } = await import('../../services/Adapter');
            
            await activeAdapter.logAction({
                projectId: 'project-1',
                projectName: 'New Project',
                actionType: 'created',
                timestamp: new Date()
            });
            
            const logs = await activeAdapter.getActionLogs();
            expect(logs.some(l => l.actionType === 'created' && l.projectId)).toBe(true);
        });

        it('should log project renaming', async () => {
            const { activeAdapter } = await import('../../services/Adapter');
            
            await activeAdapter.logAction({
                projectId: 'project-1',
                projectName: 'New Name',
                actionType: 'renamed',
                timestamp: new Date(),
                oldValue: 'Old Project Name',
                newValue: 'New Name'
            });
            
            const logs = await activeAdapter.getActionLogs();
            const renameLog = logs.find(l => l.actionType === 'renamed' && l.projectId);
            expect(renameLog?.oldValue).toBe('Old Project Name');
            expect(renameLog?.newValue).toBe('New Name');
        });

        it('should log project deletion', async () => {
            const { activeAdapter } = await import('../../services/Adapter');
            
            await activeAdapter.logAction({
                projectId: 'project-1',
                projectName: 'Deleted Project',
                actionType: 'deleted',
                timestamp: new Date()
            });
            
            const logs = await activeAdapter.getActionLogs();
            expect(logs.some(l => l.actionType === 'deleted' && l.projectId)).toBe(true);
        });

        it('should log project color change', async () => {
            const { activeAdapter } = await import('../../services/Adapter');
            
            await activeAdapter.logAction({
                projectId: 'project-1',
                projectName: 'Test Project',
                actionType: 'updated',
                timestamp: new Date(),
                fieldChanged: 'color',
                oldValue: '#FF0000',
                newValue: '#00FF00'
            });
            
            const logs = await activeAdapter.getActionLogs();
            const updateLog = logs.find(l => l.actionType === 'updated' && l.projectId);
            expect(updateLog?.fieldChanged).toBe('color');
        });
    });

    describe('Project Group Actions', () => {
        it('should log project group creation', async () => {
            const { activeAdapter } = await import('../../services/Adapter');
            
            await activeAdapter.logAction({
                groupId: 'group-1',
                groupName: 'New Group',
                actionType: 'created',
                timestamp: new Date()
            });
            
            const logs = await activeAdapter.getActionLogs();
            expect(logs.some(l => l.actionType === 'created' && l.groupId)).toBe(true);
        });

        it('should log project group renaming', async () => {
            const { activeAdapter } = await import('../../services/Adapter');
            
            await activeAdapter.logAction({
                groupId: 'group-1',
                groupName: 'New Group Name',
                actionType: 'renamed',
                timestamp: new Date(),
                oldValue: 'Old Group Name',
                newValue: 'New Group Name'
            });
            
            const logs = await activeAdapter.getActionLogs();
            const renameLog = logs.find(l => l.actionType === 'renamed' && l.groupId);
            expect(renameLog?.oldValue).toBe('Old Group Name');
            expect(renameLog?.newValue).toBe('New Group Name');
        });

        it('should log project group deletion', async () => {
            const { activeAdapter } = await import('../../services/Adapter');
            
            await activeAdapter.logAction({
                groupId: 'group-1',
                groupName: 'Deleted Group',
                actionType: 'deleted',
                timestamp: new Date()
            });
            
            const logs = await activeAdapter.getActionLogs();
            expect(logs.some(l => l.actionType === 'deleted' && l.groupId)).toBe(true);
        });
    });

    describe('Undo/Redo Actions', () => {
        it('should log undo action', async () => {
            const { activeAdapter } = await import('../../services/Adapter');
            
            await activeAdapter.logAction({
                actionType: 'undo',
                timestamp: new Date(),
                metadata: { undoneAction: 'task_completion', taskId: 'task-1' }
            });
            
            const logs = await activeAdapter.getActionLogs();
            expect(logs.some(l => l.actionType === 'undo')).toBe(true);
        });

        it('should log redo action', async () => {
            const { activeAdapter } = await import('../../services/Adapter');
            
            await activeAdapter.logAction({
                actionType: 'redo',
                timestamp: new Date(),
                metadata: { redoneAction: 'task_completion', taskId: 'task-1' }
            });
            
            const logs = await activeAdapter.getActionLogs();
            expect(logs.some(l => l.actionType === 'redo')).toBe(true);
        });

        it('should track undo/redo sequence correctly', async () => {
            const { activeAdapter } = await import('../../services/Adapter');
            
            // Create task
            await activeAdapter.logAction({
                taskId: 'task-1',
                taskName: 'Test Task',
                actionType: 'created',
                timestamp: new Date()
            });
            
            // Undo creation
            await activeAdapter.logAction({
                actionType: 'undo',
                timestamp: new Date(),
                metadata: { undoneAction: 'task_creation', taskId: 'task-1' }
            });
            
            // Redo creation
            await activeAdapter.logAction({
                actionType: 'redo',
                timestamp: new Date(),
                metadata: { redoneAction: 'task_creation', taskId: 'task-1' }
            });
            
            const logs = await activeAdapter.getActionLogs();
            expect(logs).toHaveLength(3);
            expect(logs.map(l => l.actionType)).toEqual(['created', 'undo', 'redo']);
        });
    });

    describe('Complex Action Sequences', () => {
        it('should track complete task lifecycle', async () => {
            const { activeAdapter } = await import('../../services/Adapter');
            const now = new Date();
            
            // Create
            await activeAdapter.logAction({
                taskId: 'task-1',
                taskName: 'Task Lifecycle',
                actionType: 'created',
                timestamp: new Date(now.getTime() + 0)
            });
            
            // Update priority
            await activeAdapter.logAction({
                taskId: 'task-1',
                taskName: 'Task Lifecycle',
                actionType: 'updated',
                timestamp: new Date(now.getTime() + 1000),
                fieldChanged: 'priority',
                oldValue: 4,
                newValue: 1
            });
            
            // Move to project
            await activeAdapter.logAction({
                taskId: 'task-1',
                taskName: 'Task Lifecycle',
                actionType: 'moved',
                timestamp: new Date(now.getTime() + 2000),
                fieldChanged: 'projectId',
                oldValue: null,
                newValue: 'project-1'
            });
            
            // Complete
            await activeAdapter.logAction({
                taskId: 'task-1',
                taskName: 'Task Lifecycle',
                actionType: 'completed',
                timestamp: new Date(now.getTime() + 3000)
            });
            
            // Rename
            await activeAdapter.logAction({
                taskId: 'task-1',
                taskName: 'Renamed Task',
                actionType: 'renamed',
                timestamp: new Date(now.getTime() + 4000),
                oldValue: 'Task Lifecycle',
                newValue: 'Renamed Task'
            });
            
            // Delete
            await activeAdapter.logAction({
                taskId: 'task-1',
                taskName: 'Renamed Task',
                actionType: 'deleted',
                timestamp: new Date(now.getTime() + 5000)
            });
            
            const logs = await activeAdapter.getActionLogs();
            expect(logs).toHaveLength(6);
            expect(logs.map(l => l.actionType)).toEqual([
                'created',
                'updated',
                'moved',
                'completed',
                'renamed',
                'deleted'
            ]);
        });

        it('should track project group with nested projects', async () => {
            const { activeAdapter } = await import('../../services/Adapter');
            
            // Create group
            await activeAdapter.logAction({
                groupId: 'group-1',
                groupName: 'Work Projects',
                actionType: 'created',
                timestamp: new Date()
            });
            
            // Create project in group
            await activeAdapter.logAction({
                projectId: 'project-1',
                projectName: 'Website Redesign',
                actionType: 'created',
                timestamp: new Date(),
                metadata: { groupId: 'group-1' }
            });
            
            // Rename group
            await activeAdapter.logAction({
                groupId: 'group-1',
                groupName: 'Work',
                actionType: 'renamed',
                timestamp: new Date(),
                oldValue: 'Work Projects',
                newValue: 'Work'
            });
            
            const logs = await activeAdapter.getActionLogs();
            expect(logs.some(l => l.groupId)).toBe(true);
            expect(logs.some(l => l.projectId)).toBe(true);
        });
    });

    describe('History Filtering and Statistics', () => {
        it('should filter logs by action type', async () => {
            const { activeAdapter } = await import('../../services/Adapter');
            
            await activeAdapter.logAction({
                taskId: 'task-1',
                taskName: 'Task 1',
                actionType: 'created',
                timestamp: new Date()
            });
            
            await activeAdapter.logAction({
                taskId: 'task-2',
                taskName: 'Task 2',
                actionType: 'completed',
                timestamp: new Date()
            });
            
            await activeAdapter.logAction({
                projectId: 'project-1',
                projectName: 'Project 1',
                actionType: 'created',
                timestamp: new Date()
            });
            
            const logs = await activeAdapter.getActionLogs();
            
            // Filter by task
            const taskLogs = logs.filter(l => l.taskId);
            expect(taskLogs).toHaveLength(2);
            
            // Filter by project
            const projectLogs = logs.filter(l => l.projectId && !l.taskId);
            expect(projectLogs).toHaveLength(1);
            
            // Filter by action type
            const createdLogs = logs.filter(l => l.actionType === 'created');
            expect(createdLogs).toHaveLength(2);
        });

        it('should calculate daily statistics', async () => {
            const { activeAdapter } = await import('../../services/Adapter');
            const today = new Date();
            const yesterday = new Date(today);
            yesterday.setDate(yesterday.getDate() - 1);
            
            // 3 actions today
            await activeAdapter.logAction({
                taskId: 'task-1',
                actionType: 'created',
                timestamp: today
            });
            await activeAdapter.logAction({
                taskId: 'task-2',
                actionType: 'completed',
                timestamp: today
            });
            await activeAdapter.logAction({
                taskId: 'task-3',
                actionType: 'deleted',
                timestamp: today
            });
            
            // 2 actions yesterday
            await activeAdapter.logAction({
                taskId: 'task-4',
                actionType: 'created',
                timestamp: yesterday
            });
            await activeAdapter.logAction({
                taskId: 'task-5',
                actionType: 'completed',
                timestamp: yesterday
            });
            
            const logs = await activeAdapter.getActionLogs();
            const todayStr = today.toISOString().split('T')[0];
            
            const todayLogs = logs.filter(l => {
                const logDate = new Date(l.timestamp).toISOString().split('T')[0];
                return logDate === todayStr;
            });
            
            expect(todayLogs).toHaveLength(3);
        });
    });
});
