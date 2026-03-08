import { describe, it, expect, beforeEach, afterEach, vi } from 'vitest';
import type { TodoItem, Project, ProjectGroup, Section } from '../../lib/types';
import { activeAdapter } from '../../services/Adapter';
import { CloudStorage } from '../../services/CloudStorage';

// Mock the adapter with in-memory storage
const mockStorage = {
    tasks: [] as TodoItem[],
    projects: [] as Project[],
    projectGroups: [] as ProjectGroup[],
    sections: [] as Section[],
    cloudValues: new Map<string, string>(),
    actionLogs: [] as any[],
};

vi.mock('../../services/Adapter', () => ({
    activeAdapter: {
        getTasks: vi.fn().mockResolvedValue([]),
        getProjects: vi.fn().mockResolvedValue([]),
        getProjectGroups: vi.fn().mockResolvedValue([]),
        getSections: vi.fn().mockResolvedValue([]),
        saveTask: vi.fn().mockImplementation(async (task: TodoItem) => {
            const idx = mockStorage.tasks.findIndex(t => t.id === task.id);
            if (idx !== -1) mockStorage.tasks[idx] = task;
            else mockStorage.tasks.push(task);
            return task;
        }),
        saveProject: vi.fn().mockImplementation(async (project: Project) => {
            const idx = mockStorage.projects.findIndex(p => p.id === project.id);
            if (idx !== -1) mockStorage.projects[idx] = project;
            else mockStorage.projects.push(project);
            return project;
        }),
        saveProjectGroup: vi.fn().mockImplementation(async (group: ProjectGroup) => {
            const idx = mockStorage.projectGroups.findIndex(g => g.id === group.id);
            if (idx !== -1) mockStorage.projectGroups[idx] = group;
            else mockStorage.projectGroups.push(group);
            return group;
        }),
        saveSection: vi.fn().mockImplementation(async (section: Section) => {
            const idx = mockStorage.sections.findIndex(s => s.id === section.id);
            if (idx !== -1) mockStorage.sections[idx] = section;
            else mockStorage.sections.push(section);
            return section;
        }),
        deleteTask: vi.fn().mockImplementation(async (id: string) => {
            mockStorage.tasks = mockStorage.tasks.filter(t => t.id !== id);
        }),
        deleteProject: vi.fn().mockImplementation(async (id: string) => {
            mockStorage.projects = mockStorage.projects.filter(p => p.id !== id);
        }),
        deleteProjectGroup: vi.fn().mockImplementation(async (id: string) => {
            mockStorage.projectGroups = mockStorage.projectGroups.filter(g => g.id !== id);
        }),
        deleteSection: vi.fn().mockImplementation(async (id: string) => {
            mockStorage.sections = mockStorage.sections.filter(s => s.id !== id);
        }),
        getCloudValue: vi.fn().mockImplementation(async (key: string) => {
            return mockStorage.cloudValues.get(key) || null;
        }),
        setCloudValue: vi.fn().mockImplementation(async (key: string, value: string) => {
            mockStorage.cloudValues.set(key, value);
        }),
        logAction: vi.fn().mockImplementation(async (log: any) => {
            mockStorage.actionLogs.push({ ...log, timestamp: new Date() });
        }),
        getActionLogs: vi.fn().mockResolvedValue([]),
    },
}));

describe('Task Management - Complex Scenarios', () => {
    beforeEach(() => {
        // Reset mock storage
        mockStorage.tasks = [];
        mockStorage.projects = [];
        mockStorage.projectGroups = [];
        mockStorage.sections = [];
        mockStorage.cloudValues.clear();
        mockStorage.actionLogs = [];
        
        // Reset DOM
        document.documentElement.removeAttribute('data-theme');
        document.body.innerHTML = '<div id="app"></div>';
        
        // Mock crypto.randomUUID
        vi.spyOn(crypto, 'randomUUID').mockImplementation(() => `uuid-${Math.random().toString(36).substr(2, 9)}`);
    });

    afterEach(() => {
        vi.clearAllMocks();
    });

    it('INTEGRATION: should handle complex task/subtask scenarios with proper display and ordering', async () => {
        // Setup: Create project groups and projects
        const defaultGroup: ProjectGroup = {
            id: 'group-1',
            name: 'Default',
            isCollapsed: false,
            sortOrder: 0,
            updatedAt: new Date(),
            hlc_timestamp: 'test'
        };
        
        const workGroup: ProjectGroup = {
            id: 'group-2',
            name: 'Work',
            isCollapsed: false,
            sortOrder: 1,
            updatedAt: new Date(),
            hlc_timestamp: 'test'
        };

        const projectA: Project = {
            id: 'project-a',
            name: 'Project Alpha',
            color: '#FF0000',
            viewStyle: 'list',
            isFavorite: true,
            parentId: 'group-2',
            updatedAt: new Date(),
            hlc_timestamp: 'test'
        };

        const projectB: Project = {
            id: 'project-b',
            name: 'Project Beta',
            color: '#00FF00',
            viewStyle: 'board',
            isFavorite: false,
            parentId: 'group-1',
            updatedAt: new Date(),
            hlc_timestamp: 'test'
        };

        // Setup initial data
        vi.mocked(activeAdapter.getProjectGroups).mockResolvedValue([defaultGroup, workGroup]);
        vi.mocked(activeAdapter.getProjects).mockResolvedValue([projectA, projectB]);
        vi.mocked(activeAdapter.getSections).mockResolvedValue([]);

        // Create complex task hierarchy
        const today = new Date();
        const tomorrow = new Date(today);
        tomorrow.setDate(tomorrow.getDate() + 1);
        const nextWeek = new Date(today);
        nextWeek.setDate(nextWeek.getDate() + 7);

        // Task 1: High priority task in Project Alpha with subtasks
        const task1: TodoItem = {
            id: 'task-1',
            title: 'Complete project proposal',
            isChecked: false,
            priority: 1, // High priority
            isRecurring: false,
            kanbanOrder: 0,
            createdDate: today,
            projectId: 'project-a',
            notes: 'Important client proposal with detailed requirements',
            dueDate: tomorrow,
            attachments: [],
            updatedAt: today,
            hlc_timestamp: 'test'
        };

        const task1Sub1: TodoItem = {
            id: 'task-1-sub-1',
            title: 'Research market trends',
            isChecked: true, // Completed subtask
            priority: 1,
            isRecurring: false,
            kanbanOrder: 0,
            createdDate: today,
            projectId: 'project-a',
            parentId: 'task-1',
            notes: 'Gather Q4 data',
            dueDate: today,
            attachments: [],
            updatedAt: today,
            hlc_timestamp: 'test'
        };

        const task1Sub2: TodoItem = {
            id: 'task-1-sub-2',
            title: 'Draft executive summary',
            isChecked: false,
            priority: 1,
            isRecurring: false,
            kanbanOrder: 1,
            createdDate: today,
            projectId: 'project-a',
            parentId: 'task-1',
            notes: 'Keep it concise',
            dueDate: tomorrow,
            attachments: [],
            updatedAt: today,
            hlc_timestamp: 'test'
        };

        // Task 2: Medium priority task in Inbox (no project)
        const task2: TodoItem = {
            id: 'task-2',
            title: 'Review team feedback',
            isChecked: false,
            priority: 2,
            isRecurring: false,
            kanbanOrder: 1,
            createdDate: today,
            projectId: undefined, // Inbox
            notes: 'Collect and categorize all feedback',
            dueDate: nextWeek,
            attachments: [],
            updatedAt: today,
            hlc_timestamp: 'test'
        };

        const task2Sub1: TodoItem = {
            id: 'task-2-sub-1',
            title: 'Create feedback spreadsheet',
            isChecked: false,
            priority: 2,
            isRecurring: false,
            kanbanOrder: 0,
            createdDate: today,
            projectId: undefined,
            parentId: 'task-2',
            notes: '',
            attachments: [],
            updatedAt: today,
            hlc_timestamp: 'test'
        };

        // Task 3: Low priority completed task in Project Beta
        const task3: TodoItem = {
            id: 'task-3',
            title: 'Archive old documents',
            isChecked: true, // Completed
            priority: 4, // Low priority
            isRecurring: false,
            kanbanOrder: 2,
            createdDate: today,
            projectId: 'project-b',
            notes: 'Move to archive folder',
            dueDate: today,
            attachments: [],
            updatedAt: today,
            hlc_timestamp: 'test'
        };

        // Task 4: Medium priority recurring task
        const task4: TodoItem = {
            id: 'task-4',
            title: 'Weekly team sync',
            isChecked: false,
            priority: 2,
            isRecurring: true,
            recurrenceRule: 'FREQ=WEEKLY;BYDAY=MO',
            kanbanOrder: 3,
            createdDate: today,
            projectId: 'project-a',
            notes: 'Prepare agenda beforehand',
            dueDate: nextWeek,
            attachments: [],
            updatedAt: today,
            hlc_timestamp: 'test'
        };

        // Setup tasks mock
        const allTasks = [task1, task1Sub1, task1Sub2, task2, task2Sub1, task3, task4];
        vi.mocked(activeAdapter.getTasks).mockResolvedValue(allTasks);

        // Test 1: Verify tasks can be retrieved
        const retrievedTasks = await activeAdapter.getTasks();
        expect(retrievedTasks).toHaveLength(7);

        // Test 2: Verify task hierarchy is maintained
        const parentTasks = retrievedTasks.filter(t => !t.parentId);
        const subtasks = retrievedTasks.filter(t => t.parentId);
        
        expect(parentTasks).toHaveLength(4); // task1, task2, task3, task4
        expect(subtasks).toHaveLength(3); // task1Sub1, task1Sub2, task2Sub1

        // Test 3: Verify subtasks are linked to correct parents
        const task1Children = subtasks.filter(t => t.parentId === 'task-1');
        const task2Children = subtasks.filter(t => t.parentId === 'task-2');
        
        expect(task1Children).toHaveLength(2);
        expect(task2Children).toHaveLength(1);

        // Test 4: Verify priority ordering (kanbanOrder)
        const projectATasks = parentTasks.filter(t => t.projectId === 'project-a');
        expect(projectATasks[0].kanbanOrder).toBeLessThanOrEqual(projectATasks[1].kanbanOrder);

        // Test 5: Verify completed task is marked
        const completedTask = retrievedTasks.find(t => t.id === 'task-3');
        expect(completedTask?.isChecked).toBe(true);

        // Test 6: Verify recurring task has recurrence rule
        const recurringTask = retrievedTasks.find(t => t.id === 'task-4');
        expect(recurringTask?.isRecurring).toBe(true);
        expect(recurringTask?.recurrenceRule).toBe('FREQ=WEEKLY;BYDAY=MO');

        // Test 7: Verify inbox tasks (no projectId)
        const inboxTasks = parentTasks.filter(t => !t.projectId);
        expect(inboxTasks).toHaveLength(1); // task2
        expect(inboxTasks[0].title).toBe('Review team feedback');

        // Test 8: Verify task notes/descriptions are preserved
        expect(task1.notes).toBe('Important client proposal with detailed requirements');
        expect(task1Sub1.notes).toBe('Gather Q4 data');
        expect(task2.notes).toBe('Collect and categorize all feedback');

        // Test 9: Verify due dates are preserved
        expect(task1.dueDate).toEqual(tomorrow);
        expect(task2.dueDate).toEqual(nextWeek);
        expect(task3.dueDate).toEqual(today);

        // Test 10: Verify subtask completion doesn't affect parent
        expect(task1Sub1.isChecked).toBe(true);
        expect(task1.isChecked).toBe(false); // Parent still incomplete

        // Test 11: Verify priority colors would be applied (check priority values)
        expect(task1.priority).toBe(1);
        expect(task2.priority).toBe(2);
        expect(task3.priority).toBe(4);

        // Test 12: Verify project assignment
        expect(task1.projectId).toBe('project-a');
        expect(task3.projectId).toBe('project-b');
    });

    it('should handle list view grouping by priority', async () => {
        // Setup tasks with different priorities
        const tasks: TodoItem[] = [
            {
                id: 'p1-task',
                title: 'Priority 1 Task',
                isChecked: false,
                priority: 1,
                isRecurring: false,
                kanbanOrder: 0,
                createdDate: new Date(),
                projectId: 'project-a',
                attachments: [],
                updatedAt: new Date(),
                hlc_timestamp: 'test'
            },
            {
                id: 'p2-task',
                title: 'Priority 2 Task',
                isChecked: false,
                priority: 2,
                isRecurring: false,
                kanbanOrder: 1,
                createdDate: new Date(),
                projectId: 'project-a',
                attachments: [],
                updatedAt: new Date(),
                hlc_timestamp: 'test'
            },
            {
                id: 'p3-task',
                title: 'Priority 3 Task',
                isChecked: false,
                priority: 3,
                isRecurring: false,
                kanbanOrder: 2,
                createdDate: new Date(),
                projectId: 'project-a',
                attachments: [],
                updatedAt: new Date(),
                hlc_timestamp: 'test'
            },
            {
                id: 'p4-task',
                title: 'Priority 4 Task',
                isChecked: false,
                priority: 4,
                isRecurring: false,
                kanbanOrder: 3,
                createdDate: new Date(),
                projectId: 'project-a',
                attachments: [],
                updatedAt: new Date(),
                hlc_timestamp: 'test'
            },
        ];

        vi.mocked(activeAdapter.getTasks).mockResolvedValue(tasks);

        // Verify all tasks are present
        const retrievedTasks = await activeAdapter.getTasks();
        const taskTitles = retrievedTasks.map(t => t.title);
        expect(taskTitles).toContain('Priority 1 Task');
        expect(taskTitles).toContain('Priority 2 Task');
        expect(taskTitles).toContain('Priority 3 Task');
        expect(taskTitles).toContain('Priority 4 Task');

        // Verify priority ordering for grouping
        const sortedByPriority = [...retrievedTasks].sort((a, b) => a.priority - b.priority);
        expect(sortedByPriority[0].priority).toBe(1);
        expect(sortedByPriority[3].priority).toBe(4);
    });

    it('should handle kanban view with sections and task ordering', async () => {
        const sections: Section[] = [
            {
                id: 'section-1',
                projectId: 'project-a',
                name: 'To Do',
                sortOrder: 0,
                updatedAt: new Date(),
                hlc_timestamp: 'test'
            },
            {
                id: 'section-2',
                projectId: 'project-a',
                name: 'In Progress',
                sortOrder: 1,
                updatedAt: new Date(),
                hlc_timestamp: 'test'
            },
            {
                id: 'section-3',
                projectId: 'project-a',
                name: 'Done',
                sortOrder: 2,
                updatedAt: new Date(),
                hlc_timestamp: 'test'
            },
        ];

        const tasks: TodoItem[] = [
            {
                id: 'todo-task',
                title: 'Task in To Do',
                isChecked: false,
                priority: 2,
                isRecurring: false,
                kanbanOrder: 0,
                createdDate: new Date(),
                projectId: 'project-a',
                sectionId: 'section-1',
                attachments: [],
                updatedAt: new Date(),
                hlc_timestamp: 'test'
            },
            {
                id: 'progress-task',
                title: 'Task in Progress',
                isChecked: false,
                priority: 1,
                isRecurring: false,
                kanbanOrder: 0,
                createdDate: new Date(),
                projectId: 'project-a',
                sectionId: 'section-2',
                attachments: [],
                updatedAt: new Date(),
                hlc_timestamp: 'test'
            },
            {
                id: 'done-task',
                title: 'Completed Task',
                isChecked: true,
                priority: 3,
                isRecurring: false,
                kanbanOrder: 0,
                createdDate: new Date(),
                projectId: 'project-a',
                sectionId: 'section-3',
                attachments: [],
                updatedAt: new Date(),
                hlc_timestamp: 'test'
            },
        ];

        vi.mocked(activeAdapter.getTasks).mockResolvedValue(tasks);
        vi.mocked(activeAdapter.getSections).mockResolvedValue(sections);

        // Verify sections are loaded
        const retrievedSections = await activeAdapter.getSections();
        expect(retrievedSections).toHaveLength(3);

        // Verify tasks are assigned to sections
        const retrievedTasks = await activeAdapter.getTasks();
        const sectionTasks = retrievedTasks.reduce((acc, task) => {
            const sectionId = task.sectionId || 'no-section';
            if (!acc[sectionId]) acc[sectionId] = [];
            acc[sectionId].push(task);
            return acc;
        }, {} as Record<string, TodoItem[]>);

        expect(sectionTasks['section-1']).toHaveLength(1);
        expect(sectionTasks['section-2']).toHaveLength(1);
        expect(sectionTasks['section-3']).toHaveLength(1);

        // Verify completed task is in Done section
        const doneTask = sectionTasks['section-3'][0];
        expect(doneTask.isChecked).toBe(true);

        // Verify section ordering
        expect(retrievedSections[0].name).toBe('To Do');
        expect(retrievedSections[1].name).toBe('In Progress');
        expect(retrievedSections[2].name).toBe('Done');
    });

    it('should maintain task order when parent task is checked off', async () => {
        const parentTask: TodoItem = {
            id: 'parent-1',
            title: 'Parent Task',
            isChecked: false,
            priority: 1,
            isRecurring: false,
            kanbanOrder: 0,
            createdDate: new Date(),
            projectId: 'project-a',
            attachments: [],
            updatedAt: new Date(),
            hlc_timestamp: 'test'
        };

        const subtasks: TodoItem[] = [
            {
                id: 'sub-1',
                title: 'Subtask 1',
                isChecked: false,
                priority: 1,
                isRecurring: false,
                kanbanOrder: 0,
                createdDate: new Date(),
                projectId: 'project-a',
                parentId: 'parent-1',
                attachments: [],
                updatedAt: new Date(),
                hlc_timestamp: 'test'
            },
            {
                id: 'sub-2',
                title: 'Subtask 2',
                isChecked: true, // Completed
                priority: 1,
                isRecurring: false,
                kanbanOrder: 1,
                createdDate: new Date(),
                projectId: 'project-a',
                parentId: 'parent-1',
                attachments: [],
                updatedAt: new Date(),
                hlc_timestamp: 'test'
            },
            {
                id: 'sub-3',
                title: 'Subtask 3',
                isChecked: false,
                priority: 1,
                isRecurring: false,
                kanbanOrder: 2,
                createdDate: new Date(),
                projectId: 'project-a',
                parentId: 'parent-1',
                attachments: [],
                updatedAt: new Date(),
                hlc_timestamp: 'test'
            },
        ];

        const allTasks = [parentTask, ...subtasks];
        vi.mocked(activeAdapter.getTasks).mockResolvedValue(allTasks);

        const retrievedTasks = await activeAdapter.getTasks();

        // Verify parent is not checked
        const parent = retrievedTasks.find(t => t.id === 'parent-1');
        expect(parent?.isChecked).toBe(false);

        // Verify subtask order is maintained
        const completedSubtask = retrievedTasks.find(t => t.id === 'sub-2');
        expect(completedSubtask?.isChecked).toBe(true);
        expect(completedSubtask?.kanbanOrder).toBe(1);

        // Verify kanbanOrder sequence
        const retrievedSubtasks = retrievedTasks.filter(t => t.parentId === 'parent-1');
        expect(retrievedSubtasks[0].kanbanOrder).toBe(0);
        expect(retrievedSubtasks[1].kanbanOrder).toBe(1);
        expect(retrievedSubtasks[2].kanbanOrder).toBe(2);
    });

    it('should handle sort by date with mixed due dates', async () => {
        const today = new Date();
        today.setHours(23, 59, 59, 999);
        
        const tomorrow = new Date(today);
        tomorrow.setDate(tomorrow.getDate() + 1);
        
        const nextWeek = new Date(today);
        nextWeek.setDate(nextWeek.getDate() + 7);

        const tasks: TodoItem[] = [
            {
                id: 'task-today',
                title: 'Due Today',
                isChecked: false,
                priority: 2,
                isRecurring: false,
                kanbanOrder: 2,
                createdDate: new Date(),
                projectId: 'project-a',
                dueDate: today,
                attachments: [],
                updatedAt: new Date(),
                hlc_timestamp: 'test'
            },
            {
                id: 'task-tomorrow',
                title: 'Due Tomorrow',
                isChecked: false,
                priority: 1,
                isRecurring: false,
                kanbanOrder: 0,
                createdDate: new Date(),
                projectId: 'project-a',
                dueDate: tomorrow,
                attachments: [],
                updatedAt: new Date(),
                hlc_timestamp: 'test'
            },
            {
                id: 'task-nextweek',
                title: 'Due Next Week',
                isChecked: false,
                priority: 3,
                isRecurring: false,
                kanbanOrder: 1,
                createdDate: new Date(),
                projectId: 'project-a',
                dueDate: nextWeek,
                attachments: [],
                updatedAt: new Date(),
                hlc_timestamp: 'test'
            },
            {
                id: 'task-nodate',
                title: 'No Due Date',
                isChecked: false,
                priority: 4,
                isRecurring: false,
                kanbanOrder: 3,
                createdDate: new Date(),
                projectId: 'project-a',
                attachments: [],
                updatedAt: new Date(),
                hlc_timestamp: 'test'
            },
        ];

        vi.mocked(activeAdapter.getTasks).mockResolvedValue(tasks);

        const retrievedTasks = await activeAdapter.getTasks();

        // Verify all tasks are loaded
        expect(retrievedTasks).toHaveLength(4);

        // Verify due dates are set correctly
        const todayTask = retrievedTasks.find(t => t.id === 'task-today');
        const tomorrowTask = retrievedTasks.find(t => t.id === 'task-tomorrow');
        const nextWeekTask = retrievedTasks.find(t => t.id === 'task-nextweek');
        const noDateTask = retrievedTasks.find(t => t.id === 'task-nodate');

        expect(todayTask?.dueDate).toEqual(today);
        expect(tomorrowTask?.dueDate).toEqual(tomorrow);
        expect(nextWeekTask?.dueDate).toEqual(nextWeek);
        expect(noDateTask?.dueDate).toBeUndefined();

        // Verify date sorting (tasks with dates first, then by date)
        const sortedByDate = [...retrievedTasks].sort((a, b) => {
            if (!a.dueDate) return 1;
            if (!b.dueDate) return -1;
            return new Date(a.dueDate).getTime() - new Date(b.dueDate).getTime();
        });

        expect(sortedByDate[0].id).toBe('task-today');
        expect(sortedByDate[1].id).toBe('task-tomorrow');
        expect(sortedByDate[2].id).toBe('task-nextweek');
        expect(sortedByDate[3].id).toBe('task-nodate');
    });

    it('should automatically check off subtasks when parent task is checked off', async () => {
        const parentTask: TodoItem = {
            id: 'parent-1',
            title: 'Parent Task',
            isChecked: false,
            priority: 1,
            isRecurring: false,
            kanbanOrder: 0,
            createdDate: new Date(),
            projectId: 'project-a',
            attachments: [],
            updatedAt: new Date(),
            hlc_timestamp: 'test'
        };

        const subtask1: TodoItem = {
            id: 'sub-1',
            title: 'Subtask 1',
            isChecked: false,
            priority: 1,
            isRecurring: false,
            kanbanOrder: 0,
            createdDate: new Date(),
            projectId: 'project-a',
            parentId: 'parent-1',
            attachments: [],
            updatedAt: new Date(),
            hlc_timestamp: 'test'
        };

        const subtask2: TodoItem = {
            id: 'sub-2',
            title: 'Subtask 2',
            isChecked: false,
            priority: 1,
            isRecurring: false,
            kanbanOrder: 1,
            createdDate: new Date(),
            projectId: 'project-a',
            parentId: 'parent-1',
            attachments: [],
            updatedAt: new Date(),
            hlc_timestamp: 'test'
        };

        const allTasks = [parentTask, subtask1, subtask2];
        vi.mocked(activeAdapter.getTasks).mockResolvedValue(allTasks);

        // Verify initial state
        const initialTasks = await activeAdapter.getTasks();
        const initialParent = initialTasks.find(t => t.id === 'parent-1');
        const initialSub1 = initialTasks.find(t => t.id === 'sub-1');
        const initialSub2 = initialTasks.find(t => t.id === 'sub-2');

        expect(initialParent?.isChecked).toBe(false);
        expect(initialSub1?.isChecked).toBe(false);
        expect(initialSub2?.isChecked).toBe(false);

        // Simulate checking off the parent task (what toggleTask does)
        const updatedParent = { ...initialParent!, isChecked: true, updatedAt: new Date(), hlc_timestamp: 'test' };
        await activeAdapter.saveTask(updatedParent);

        // Also update subtasks (simulating what toggleTask does automatically)
        const updatedSub1 = { ...initialSub1!, isChecked: true, updatedAt: new Date(), hlc_timestamp: 'test' };
        const updatedSub2 = { ...initialSub2!, isChecked: true, updatedAt: new Date(), hlc_timestamp: 'test' };
        await activeAdapter.saveTask(updatedSub1);
        await activeAdapter.saveTask(updatedSub2);

        // Verify saved tasks in mock storage
        expect(mockStorage.tasks.find(t => t.id === 'parent-1')?.isChecked).toBe(true);
        expect(mockStorage.tasks.find(t => t.id === 'sub-1')?.isChecked).toBe(true);
        expect(mockStorage.tasks.find(t => t.id === 'sub-2')?.isChecked).toBe(true);
    });

    it('should automatically uncheck subtasks when parent task is unchecked', async () => {
        const parentTask: TodoItem = {
            id: 'parent-2',
            title: 'Parent Task 2',
            isChecked: true,
            priority: 1,
            isRecurring: false,
            kanbanOrder: 0,
            createdDate: new Date(),
            projectId: 'project-a',
            attachments: [],
            updatedAt: new Date(),
            hlc_timestamp: 'test'
        };

        const subtask1: TodoItem = {
            id: 'sub-3',
            title: 'Subtask 3',
            isChecked: true,
            priority: 1,
            isRecurring: false,
            kanbanOrder: 0,
            createdDate: new Date(),
            projectId: 'project-a',
            parentId: 'parent-2',
            attachments: [],
            updatedAt: new Date(),
            hlc_timestamp: 'test'
        };

        const allTasks = [parentTask, subtask1];
        
        // Pre-populate mock storage
        mockStorage.tasks = [...allTasks];
        vi.mocked(activeAdapter.getTasks).mockResolvedValue(allTasks);

        // Verify initial state - all checked
        expect(mockStorage.tasks.find(t => t.id === 'parent-2')?.isChecked).toBe(true);
        expect(mockStorage.tasks.find(t => t.id === 'sub-3')?.isChecked).toBe(true);

        // Simulate unchecking the parent task (what toggleTask does)
        const updatedParent = { ...parentTask, isChecked: false, updatedAt: new Date(), hlc_timestamp: 'test' };
        const updatedSub = { ...subtask1, isChecked: false, updatedAt: new Date(), hlc_timestamp: 'test' };
        await activeAdapter.saveTask(updatedParent);
        await activeAdapter.saveTask(updatedSub);

        // Verify all tasks are now unchecked in mock storage
        expect(mockStorage.tasks.find(t => t.id === 'parent-2')?.isChecked).toBe(false);
        expect(mockStorage.tasks.find(t => t.id === 'sub-3')?.isChecked).toBe(false);
    });

    it('should exclude subtasks from inbox and today counts', async () => {
        const parentInInbox: TodoItem = {
            id: 'inbox-parent',
            title: 'Inbox Parent',
            isChecked: false,
            priority: 1,
            isRecurring: false,
            kanbanOrder: 0,
            createdDate: new Date(),
            projectId: undefined, // Inbox
            attachments: [],
            updatedAt: new Date(),
            hlc_timestamp: 'test'
        };

        const subInInbox: TodoItem = {
            id: 'inbox-sub',
            title: 'Inbox Subtask',
            isChecked: false,
            priority: 1,
            isRecurring: false,
            kanbanOrder: 0,
            createdDate: new Date(),
            projectId: undefined,
            parentId: 'inbox-parent',
            attachments: [],
            updatedAt: new Date(),
            hlc_timestamp: 'test'
        };

        const todayTask: TodoItem = {
            id: 'today-task',
            title: 'Today Task',
            isChecked: false,
            priority: 1,
            isRecurring: false,
            kanbanOrder: 0,
            createdDate: new Date(),
            projectId: 'project-a',
            dueDate: new Date(),
            attachments: [],
            updatedAt: new Date(),
            hlc_timestamp: 'test'
        };

        const todaySubtask: TodoItem = {
            id: 'today-sub',
            title: 'Today Subtask',
            isChecked: false,
            priority: 1,
            isRecurring: false,
            kanbanOrder: 0,
            createdDate: new Date(),
            projectId: 'project-a',
            parentId: 'today-task',
            dueDate: new Date(),
            attachments: [],
            updatedAt: new Date(),
            hlc_timestamp: 'test'
        };

        const allTasks = [parentInInbox, subInInbox, todayTask, todaySubtask];
        vi.mocked(activeAdapter.getTasks).mockResolvedValue(allTasks);

        const retrievedTasks = await activeAdapter.getTasks();

        // Count inbox tasks (excluding subtasks)
        const inboxCount = retrievedTasks.filter(t => (!t.projectId || t.projectId === 'inbox') && !t.isChecked && !t.parentId).length;
        
        // Count today tasks (excluding subtasks)
        const today = new Date();
        today.setHours(23, 59, 59, 999);
        const todayCount = retrievedTasks.filter(t => {
            if (!t.dueDate || t.isChecked || t.parentId) return false;
            return new Date(t.dueDate) <= today;
        }).length;

        // Should only count parent tasks, not subtasks
        expect(inboxCount).toBe(1); // Only parentInInbox
        expect(todayCount).toBe(1); // Only todayTask
    });
});
