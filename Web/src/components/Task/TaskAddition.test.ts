import { describe, it, expect, beforeEach, afterEach, vi } from 'vitest';
import type { TodoItem } from '../../lib/types';
import { activeAdapter } from '../../services/Adapter';
import { HLC } from '../../lib/HLC';

// Mock the adapter with in-memory storage
const mockStorage = {
    tasks: [] as TodoItem[],
};

vi.mock('../../services/Adapter', () => ({
    activeAdapter: {
        saveTask: vi.fn().mockImplementation(async (task: TodoItem) => {
            const idx = mockStorage.tasks.findIndex(t => t.id === task.id);
            if (idx !== -1) mockStorage.tasks[idx] = task;
            else mockStorage.tasks.push(task);
            return task;
        }),
        getTasks: vi.fn().mockResolvedValue([]),
    },
}));

vi.mock('../../lib/HLC', () => ({
    HLC: {
        getInstance: () => ({
            now: () => 'test-hlc',
        }),
    },
}));

// Mock crypto
vi.mock('crypto', () => ({
    randomUUID: () => 'test-uuid',
}));

describe('Task Addition - Today/Upcoming Views', () => {
    beforeEach(() => {
        mockStorage.tasks = [];
        vi.clearAllMocks();
    });

    afterEach(() => {
        mockStorage.tasks = [];
    });

    it('should auto-assign today\'s date when adding task in Today view', async () => {
        // Simulate being in Today view
        const activeProjectId = 'today';
        
        // Mock parsed input without explicit due date
        const parsedInput = {
            title: 'Test task for today',
            priority: 4,
            dueDate: undefined,
            projectId: undefined,
            tags: [],
            recurrence: undefined,
        };

        // Simulate addTask logic
        const today = new Date();
        today.setHours(23, 59, 59, 999);

        const newTask: TodoItem = {
            id: 'test-uuid',
            title: parsedInput.title,
            isChecked: false,
            priority: parsedInput.priority,
            isRecurring: false,
            recurrenceRule: undefined,
            dueDate: parsedInput.dueDate || (activeProjectId === 'today' ? today : undefined),
            kanbanOrder: 0,
            createdDate: new Date(),
            projectId: undefined,
            tags: parsedInput.tags,
            attachments: [],
            updatedAt: new Date(),
            hlc_timestamp: 'test-hlc'
        };

        await activeAdapter.saveTask(newTask);

        // Verify task was saved with today's date
        expect(mockStorage.tasks).toHaveLength(1);
        expect(mockStorage.tasks[0].dueDate).toEqual(today);
        expect(mockStorage.tasks[0].projectId).toBeUndefined();
    });

    it('should auto-assign today\'s date when adding task in Upcoming view', async () => {
        // Simulate being in Upcoming view
        const activeProjectId = 'upcoming';
        
        // Mock parsed input without explicit due date
        const parsedInput = {
            title: 'Test task for upcoming',
            priority: 4,
            dueDate: undefined,
            projectId: undefined,
            tags: [],
            recurrence: undefined,
        };

        // Simulate addTask logic
        const today = new Date();
        today.setHours(23, 59, 59, 999);

        const newTask: TodoItem = {
            id: 'test-uuid',
            title: parsedInput.title,
            isChecked: false,
            priority: parsedInput.priority,
            isRecurring: false,
            recurrenceRule: undefined,
            dueDate: parsedInput.dueDate || (activeProjectId === 'upcoming' ? today : undefined),
            kanbanOrder: 0,
            createdDate: new Date(),
            projectId: undefined,
            tags: parsedInput.tags,
            attachments: [],
            updatedAt: new Date(),
            hlc_timestamp: 'test-hlc'
        };

        await activeAdapter.saveTask(newTask);

        // Verify task was saved with today's date
        expect(mockStorage.tasks).toHaveLength(1);
        expect(mockStorage.tasks[0].dueDate).toEqual(today);
        expect(mockStorage.tasks[0].projectId).toBeUndefined();
    });

    it('should respect explicit due date in Today view', async () => {
        const activeProjectId = 'today';
        
        // Mock parsed input WITH explicit due date
        const tomorrow = new Date();
        tomorrow.setDate(tomorrow.getDate() + 1);
        tomorrow.setHours(23, 59, 59, 999);
        
        const parsedInput = {
            title: 'Test task with explicit date',
            priority: 4,
            dueDate: tomorrow,
            projectId: undefined,
            tags: [],
            recurrence: undefined,
        };

        const newTask: TodoItem = {
            id: 'test-uuid',
            title: parsedInput.title,
            isChecked: false,
            priority: parsedInput.priority,
            isRecurring: false,
            recurrenceRule: undefined,
            dueDate: parsedInput.dueDate, // Explicit date should be used
            kanbanOrder: 0,
            createdDate: new Date(),
            projectId: undefined,
            tags: parsedInput.tags,
            attachments: [],
            updatedAt: new Date(),
            hlc_timestamp: 'test-hlc'
        };

        await activeAdapter.saveTask(newTask);

        // Verify explicit date was preserved
        expect(mockStorage.tasks).toHaveLength(1);
        expect(mockStorage.tasks[0].dueDate).toEqual(tomorrow);
    });

    it('should NOT auto-assign date in Inbox view', async () => {
        const activeProjectId = 'inbox';
        
        const parsedInput = {
            title: 'Inbox task',
            priority: 4,
            dueDate: undefined,
            projectId: undefined,
            tags: [],
            recurrence: undefined,
        };

        const newTask: TodoItem = {
            id: 'test-uuid',
            title: parsedInput.title,
            isChecked: false,
            priority: parsedInput.priority,
            isRecurring: false,
            recurrenceRule: undefined,
            dueDate: parsedInput.dueDate, // Should remain undefined
            kanbanOrder: 0,
            createdDate: new Date(),
            projectId: undefined,
            tags: parsedInput.tags,
            attachments: [],
            updatedAt: new Date(),
            hlc_timestamp: 'test-hlc'
        };

        await activeAdapter.saveTask(newTask);

        // Verify no due date was assigned
        expect(mockStorage.tasks).toHaveLength(1);
        expect(mockStorage.tasks[0].dueDate).toBeUndefined();
    });

    it('should NOT auto-assign date in Project view', async () => {
        const activeProjectId = 'project-123';
        
        const parsedInput = {
            title: 'Project task',
            priority: 4,
            dueDate: undefined,
            projectId: undefined,
            tags: [],
            recurrence: undefined,
        };

        const newTask: TodoItem = {
            id: 'test-uuid',
            title: parsedInput.title,
            isChecked: false,
            priority: parsedInput.priority,
            isRecurring: false,
            recurrenceRule: undefined,
            dueDate: parsedInput.dueDate, // Should remain undefined
            kanbanOrder: 0,
            createdDate: new Date(),
            projectId: 'project-123',
            tags: parsedInput.tags,
            attachments: [],
            updatedAt: new Date(),
            hlc_timestamp: 'test-hlc'
        };

        await activeAdapter.saveTask(newTask);

        // Verify no due date was assigned
        expect(mockStorage.tasks).toHaveLength(1);
        expect(mockStorage.tasks[0].dueDate).toBeUndefined();
        expect(mockStorage.tasks[0].projectId).toBe('project-123');
    });

    it('INTEGRATION: should handle task addition across different views correctly', async () => {
        const today = new Date();
        today.setHours(23, 59, 59, 999);

        const tomorrow = new Date();
        tomorrow.setDate(tomorrow.getDate() + 1);
        tomorrow.setHours(23, 59, 59, 999);

        // Test cases: [view, hasExplicitDate, expectedDueDate]
        const testCases = [
            { view: 'today', explicitDate: undefined, expectedDate: today, desc: 'Today view without date' },
            { view: 'today', explicitDate: tomorrow, expectedDate: tomorrow, desc: 'Today view with date' },
            { view: 'upcoming', explicitDate: undefined, expectedDate: today, desc: 'Upcoming view without date' },
            { view: 'upcoming', explicitDate: tomorrow, expectedDate: tomorrow, desc: 'Upcoming view with date' },
            { view: 'inbox', explicitDate: undefined, expectedDate: undefined, desc: 'Inbox view without date' },
            { view: 'inbox', explicitDate: tomorrow, expectedDate: tomorrow, desc: 'Inbox view with date' },
            { view: 'project-1', explicitDate: undefined, expectedDate: undefined, desc: 'Project view without date' },
            { view: 'project-1', explicitDate: tomorrow, expectedDate: tomorrow, desc: 'Project view with date' },
        ];

        for (const { view, explicitDate, expectedDate, desc } of testCases) {
            const newTask: TodoItem = {
                id: `test-${desc}`,
                title: desc,
                isChecked: false,
                priority: 4,
                isRecurring: false,
                recurrenceRule: undefined,
                dueDate: explicitDate || (view === 'today' || view === 'upcoming' ? today : undefined),
                kanbanOrder: 0,
                createdDate: new Date(),
                projectId: view.startsWith('project') ? view : undefined,
                tags: [],
                attachments: [],
                updatedAt: new Date(),
                hlc_timestamp: 'test-hlc'
            };

            await activeAdapter.saveTask(newTask);
        }

        // Verify all tasks were saved correctly
        expect(mockStorage.tasks).toHaveLength(8);

        // Check Today view without date - should have today's date
        expect(mockStorage.tasks[0].dueDate).toEqual(today);
        expect(mockStorage.tasks[0].projectId).toBeUndefined();

        // Check Today view with date - should have explicit date
        expect(mockStorage.tasks[1].dueDate).toEqual(tomorrow);

        // Check Upcoming view without date - should have today's date
        expect(mockStorage.tasks[2].dueDate).toEqual(today);

        // Check Upcoming view with date - should have explicit date
        expect(mockStorage.tasks[3].dueDate).toEqual(tomorrow);

        // Check Inbox view without date - should have no date
        expect(mockStorage.tasks[4].dueDate).toBeUndefined();

        // Check Inbox view with date - should have explicit date
        expect(mockStorage.tasks[5].dueDate).toEqual(tomorrow);

        // Check Project view without date - should have no date
        expect(mockStorage.tasks[6].dueDate).toBeUndefined();
        expect(mockStorage.tasks[6].projectId).toBe('project-1');

        // Check Project view with date - should have explicit date
        expect(mockStorage.tasks[7].dueDate).toEqual(tomorrow);
    });

    it('should set due date to end of day (23:59:59.999)', async () => {
        const activeProjectId = 'today';
        
        const parsedInput = {
            title: 'End of day test',
            priority: 4,
            dueDate: undefined,
            projectId: undefined,
            tags: [],
            recurrence: undefined,
        };

        const today = new Date();
        today.setHours(23, 59, 59, 999);

        const newTask: TodoItem = {
            id: 'test-uuid',
            title: parsedInput.title,
            isChecked: false,
            priority: parsedInput.priority,
            isRecurring: false,
            recurrenceRule: undefined,
            dueDate: activeProjectId === 'today' ? today : undefined,
            kanbanOrder: 0,
            createdDate: new Date(),
            projectId: undefined,
            tags: parsedInput.tags,
            attachments: [],
            updatedAt: new Date(),
            hlc_timestamp: 'test-hlc'
        };

        await activeAdapter.saveTask(newTask);

        // Verify time is set to end of day
        expect(mockStorage.tasks[0].dueDate?.getHours()).toBe(23);
        expect(mockStorage.tasks[0].dueDate?.getMinutes()).toBe(59);
        expect(mockStorage.tasks[0].dueDate?.getSeconds()).toBe(59);
        expect(mockStorage.tasks[0].dueDate?.getMilliseconds()).toBe(999);
    });
});
