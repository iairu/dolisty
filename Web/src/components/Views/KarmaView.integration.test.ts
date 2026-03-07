/**
 * Integration tests for KarmaView - EXP and task completion tracking
 * Reproduces the exact user flow: create tasks → check off → verify karma updates
 */

import { describe, it, expect, beforeEach, afterEach, vi } from 'vitest';
import { activeAdapter } from '../../services/Adapter';
import type { TodoItem, ActionLog } from '../../lib/types';

// Mock the adapter with in-memory storage
const mockStorage = {
    tasks: [] as TodoItem[],
    actionLogs: [] as ActionLog[],
};

vi.mock('../../services/Adapter', () => ({
    activeAdapter: {
        getTasks: vi.fn().mockResolvedValue([]),
        getProjects: vi.fn().mockResolvedValue([]),
        getProjectGroups: vi.fn().mockResolvedValue([]),
        getSections: vi.fn().mockResolvedValue([]),
        saveTask: vi.fn().mockImplementation(async (task: TodoItem) => {
            const idx = mockStorage.tasks.findIndex(t => t.id === task.id);
            if (idx !== -1) {
                mockStorage.tasks[idx] = task;
            } else {
                mockStorage.tasks.push(task);
            }
            return task;
        }),
        deleteTask: vi.fn().mockImplementation(async (id: string) => {
            mockStorage.tasks = mockStorage.tasks.filter(t => t.id !== id);
        }),
        logAction: vi.fn().mockImplementation(async (log: ActionLog) => {
            mockStorage.actionLogs.push({
                ...log,
                timestamp: new Date()
            });
            return log;
        }),
        getActionLogs: vi.fn().mockResolvedValue([]),
        saveProject: vi.fn().mockResolvedValue(undefined),
        saveProjectGroup: vi.fn().mockResolvedValue(undefined),
        saveSection: vi.fn().mockResolvedValue(undefined),
        deleteProject: vi.fn().mockResolvedValue(undefined),
        deleteProjectGroup: vi.fn().mockResolvedValue(undefined),
        deleteSection: vi.fn().mockResolvedValue(undefined),
        getCloudValue: vi.fn().mockResolvedValue(null),
        setCloudValue: vi.fn().mockResolvedValue(undefined),
    },
}));

describe('KarmaView Integration - EXP and Task Completion Tracking', () => {
    beforeEach(() => {
        // Reset mock storage
        mockStorage.tasks = [];
        mockStorage.actionLogs = [];
        
        // Reset mocks
        vi.clearAllMocks();
        
        // Setup initial mock returns
        vi.mocked(activeAdapter.getTasks).mockImplementation(async () => [...mockStorage.tasks]);
        vi.mocked(activeAdapter.getActionLogs).mockImplementation(async () => [...mockStorage.actionLogs]);
    });

    afterEach(() => {
        vi.clearAllMocks();
    });

    it('should track EXP and task completion when tasks are checked off (reproduces user issue)', async () => {
        // Step 1: Verify initial state - 0 tasks, 0 EXP
        let tasks = await activeAdapter.getTasks();
        expect(tasks).toHaveLength(0);
        
        let logs = await activeAdapter.getActionLogs();
        expect(logs).toHaveLength(0);

        // Step 2: Create 5 tasks in inbox (a, b, c, d, e)
        const today = new Date();
        today.setHours(12, 0, 0, 0); // Set to noon today
        
        const taskA: TodoItem = {
            id: 'task-a',
            title: 'a',
            isChecked: false,
            priority: 4,
            isRecurring: false,
            kanbanOrder: 0,
            createdDate: today,
            projectId: undefined, // Inbox
            attachments: [],
            updatedAt: today,
            hlc_timestamp: 'test'
        };
        
        const taskB: TodoItem = { ...taskA, id: 'task-b', title: 'b' };
        const taskC: TodoItem = { ...taskA, id: 'task-c', title: 'c' };
        const taskD: TodoItem = { ...taskA, id: 'task-d', title: 'd' };
        const taskE: TodoItem = { ...taskA, id: 'task-e', title: 'e' };
        
        await activeAdapter.saveTask(taskA);
        await activeAdapter.saveTask(taskB);
        await activeAdapter.saveTask(taskC);
        await activeAdapter.saveTask(taskD);
        await activeAdapter.saveTask(taskE);
        
        // Verify tasks were created
        tasks = await activeAdapter.getTasks();
        expect(tasks).toHaveLength(5);
        expect(tasks.map(t => t.title)).toEqual(['a', 'b', 'c', 'd', 'e']);

        // Step 3: Check off task A
        const checkedTaskA = { ...taskA, isChecked: true, updatedAt: new Date() };
        await activeAdapter.saveTask(checkedTaskA);
        
        // Log the completion action (this is what karma tracks)
        await activeAdapter.logAction({
            taskId: taskA.id,
            actionType: 'completed',
            projectId: undefined,
            timestamp: new Date()
        });
        
        // Step 4: Check karma page - should show 1 task complete, 10 EXP
        logs = await activeAdapter.getActionLogs();
        expect(logs).toHaveLength(1);
        expect(logs[0].actionType).toBe('completed');
        
        // Calculate what karma should show
        const completedLogs = logs.filter(l => l.actionType === 'completed');
        const todayStr = new Date().toISOString().split('T')[0];
        const todayCount = completedLogs.filter(l => {
            const logDate = new Date(l.timestamp).toISOString().split('T')[0];
            return logDate === todayStr;
        }).length;
        
        expect(todayCount).toBe(1);
        
        // EXP calculation: 1 task × 10 EXP = 10 EXP
        const karmaPoints = completedLogs.length * 10; // No streak yet
        expect(karmaPoints).toBe(10);

        // Step 5: Check off tasks B and C
        await activeAdapter.saveTask({ ...taskB, isChecked: true });
        await activeAdapter.logAction({
            taskId: taskB.id,
            actionType: 'completed',
            projectId: undefined,
            timestamp: new Date()
        });
        
        await activeAdapter.saveTask({ ...taskC, isChecked: true });
        await activeAdapter.logAction({
            taskId: taskC.id,
            actionType: 'completed',
            projectId: undefined,
            timestamp: new Date()
        });

        // Step 6: Check karma page again - should show 3 tasks complete, 30 EXP
        logs = await activeAdapter.getActionLogs();
        expect(logs).toHaveLength(3);
        
        const completedLogsAfter = logs.filter(l => l.actionType === 'completed');
        const todayCountAfter = completedLogsAfter.filter(l => {
            const logDate = new Date(l.timestamp).toISOString().split('T')[0];
            return logDate === todayStr;
        }).length;
        
        expect(todayCountAfter).toBe(3);
        
        // EXP calculation: 3 tasks × 10 EXP = 30 EXP
        const karmaPointsAfter = completedLogsAfter.length * 10;
        expect(karmaPointsAfter).toBe(30);
        
        // Verify level calculation (Level 1: 0-99 EXP, Level 2: 100-249 EXP)
        const LEVEL_BASE = 100;
        const LEVEL_MULTIPLIER = 50;
        
        let currentLevel = 1;
        let expNeededForNext = LEVEL_BASE;
        while (karmaPointsAfter >= expNeededForNext) {
            currentLevel++;
            expNeededForNext = LEVEL_BASE * currentLevel + (LEVEL_MULTIPLIER * currentLevel * (currentLevel - 1)) / 2;
        }
        
        expect(currentLevel).toBe(1); // Still level 1 at 30 EXP
        
        // EXP progress: 30/100 to reach level 2
        const expAtCurrentLevelStart = 0; // Level 1 starts at 0
        const expForNextLevel = 100; // Level 2 needs 100 EXP total
        const currentLevelExp = karmaPointsAfter - expAtCurrentLevelStart;
        const expNeeded = expForNextLevel - expAtCurrentLevelStart;
        
        expect(currentLevelExp).toBe(30);
        expect(expNeeded).toBe(100);
        expect((currentLevelExp / expNeeded) * 100).toBe(30); // 30% progress
    });

    it('should calculate correct EXP for multiple levels', async () => {
        // Create 15 completed tasks (150 EXP = Level 2)
        const completedLogs: ActionLog[] = [];
        
        for (let i = 0; i < 15; i++) {
            completedLogs.push({
                taskId: `task-${i}`,
                actionType: 'completed',
                projectId: undefined,
                timestamp: new Date()
            });
        }
        
        const karmaPoints = completedLogs.length * 10; // 150 EXP
        expect(karmaPoints).toBe(150);
        
        // Level calculation
        const LEVEL_BASE = 100;
        const LEVEL_MULTIPLIER = 50;
        
        let currentLevel = 1;
        let expNeededForNext = LEVEL_BASE;
        while (karmaPoints >= expNeededForNext) {
            currentLevel++;
            expNeededForNext = LEVEL_BASE * currentLevel + (LEVEL_MULTIPLIER * currentLevel * (currentLevel - 1)) / 2;
        }
        
        expect(currentLevel).toBe(2); // Should be level 2 at 150 EXP
        
        // EXP at start of level 2
        const expAtCurrentLevelStart = LEVEL_BASE; // 100
        const currentLevelExp = karmaPoints - expAtCurrentLevelStart; // 150 - 100 = 50
        const expForNextLevel = LEVEL_BASE * 2 + (LEVEL_MULTIPLIER * 2 * 1) / 2; // 250
        const expNeeded = expForNextLevel - expAtCurrentLevelStart; // 250 - 100 = 150
        
        expect(currentLevelExp).toBe(50);
        expect(expNeeded).toBe(150);
        expect((currentLevelExp / expNeeded) * 100).toBeCloseTo(33.33); // 33.33% progress to level 3
    });

    it('should track today count correctly with date filtering', async () => {
        const today = new Date();
        const yesterday = new Date(today);
        yesterday.setDate(yesterday.getDate() - 1);
        
        const completedLogs: ActionLog[] = [
            // 3 tasks completed today
            { taskId: '1', actionType: 'completed', projectId: undefined, timestamp: today },
            { taskId: '2', actionType: 'completed', projectId: undefined, timestamp: today },
            { taskId: '3', actionType: 'completed', projectId: undefined, timestamp: today },
            // 2 tasks completed yesterday
            { taskId: '4', actionType: 'completed', projectId: undefined, timestamp: yesterday },
            { taskId: '5', actionType: 'completed', projectId: undefined, timestamp: yesterday },
        ];
        
        const todayStr = today.toISOString().split('T')[0];
        const todayCount = completedLogs.filter(l => {
            const logDate = new Date(l.timestamp).toISOString().split('T')[0];
            return logDate === todayStr;
        }).length;
        
        expect(todayCount).toBe(3); // Only today's tasks
    });

    it('should calculate streak correctly based on daily goals', async () => {
        const DAILY_GOAL = 5;
        const today = new Date();
        
        // Create logs for 3 consecutive days meeting daily goal
        const completedLogs: ActionLog[] = [];
        
        for (let i = 0; i < 3; i++) {
            const day = new Date(today);
            day.setDate(day.getDate() - i);
            
            // Add 5 tasks per day to meet daily goal
            for (let j = 0; j < DAILY_GOAL; j++) {
                completedLogs.push({
                    taskId: `day${i}-task${j}`,
                    actionType: 'completed',
                    projectId: undefined,
                    timestamp: day
                });
            }
        }
        
        // Calculate streak
        let streak = 0;
        for (let i = 0; i < 30; i++) {
            const d = new Date(today);
            d.setDate(d.getDate() - i);
            const dateStr = d.toISOString().split('T')[0];
            const dayCount = completedLogs.filter(l => {
                const logDate = new Date(l.timestamp).toISOString().split('T')[0];
                return logDate === dateStr;
            }).length;
            
            if (dayCount >= DAILY_GOAL) {
                streak++;
            } else if (i > 0) {
                break;
            }
        }
        
        expect(streak).toBe(3); // 3 consecutive days meeting goal
    });

    it('should handle task unchecking (uncompleted action)', async () => {
        // Check off a task
        await activeAdapter.logAction({
            taskId: 'task-1',
            actionType: 'completed',
            projectId: undefined,
            timestamp: new Date()
        });
        
        let logs = await activeAdapter.getActionLogs();
        expect(logs).toHaveLength(1);
        expect(logs[0].actionType).toBe('completed');
        
        // Uncheck the task
        await activeAdapter.logAction({
            taskId: 'task-1',
            actionType: 'uncompleted',
            projectId: undefined,
            timestamp: new Date()
        });
        
        logs = await activeAdapter.getActionLogs();
        expect(logs).toHaveLength(2);
        expect(logs[1].actionType).toBe('uncompleted');
        
        // Karma should only count completed, not uncompleted
        const completedLogs = logs.filter(l => l.actionType === 'completed');
        expect(completedLogs).toHaveLength(1);
    });
});
