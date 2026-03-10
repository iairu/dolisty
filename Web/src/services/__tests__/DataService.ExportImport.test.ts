// @vitest-environment jsdom
/**
 * Extensive unit tests for DataService export and import functionality.
 * Tests complex data scenarios including:
 * - Export with all data types
 * - Import with complex nested data
 * - Import with missing fields
 * - Import with special characters
 * - Date handling
 * - Export/Import roundtrip
 * - Large datasets
 * - Priority levels
 * - Recurring tasks
 * - Subtasks
 * - Tags
 * - Attachments
 * - Error handling
 */

import { describe, it, expect, beforeEach, vi } from 'vitest';

// Mock window.location.reload
const reloadCalls: number[] = [];
Object.defineProperty(window, 'location', {
    value: {
        ...window.location,
        reload: () => { reloadCalls.push(1); }
    },
    writable: true,
});

// Mock Blob and URL for download testing
const createdBlobs: { blob: Blob; filename: string }[] = [];
const originalBlob = window.Blob;
const originalCreateObjectURL = URL.createObjectURL;
const originalRevokeObjectURL = URL.revokeObjectURL;
const originalAnchor = document.createElement('a');

describe('DataService — Export JSON Complex Data', () => {
    beforeEach(() => {
        localStorage.clear();
        reloadCalls.length = 0;
        createdBlobs.length = 0;
        
        // Mock download to capture blob
        vi.spyOn(URL, 'createObjectURL').mockImplementation((blob) => {
            createdBlobs.push({ blob: blob as Blob, filename: 'test.json' });
            return 'mock-url';
        });
        vi.spyOn(URL, 'revokeObjectURL').mockImplementation(() => {});
    });

    it('exports all data types with correct structure', async () => {
        const { DataService, STORAGE_KEYS } = await import('../DataService');
        const { activeAdapter } = await import('../Adapter');

        // Setup complex test data
        const testTasks = [
            {
                id: 'task-1',
                title: 'Task with all fields',
                isChecked: false,
                priority: 1,
                isRecurring: true,
                recurrenceRule: { frequency: 'daily', interval: 1 },
                dueDate: new Date('2024-01-15').toISOString(),
                dueTime: '14:30',
                projectId: 'project-1',
                sectionId: 'section-1',
                parentId: null,
                tags: ['urgent', 'work'],
                notes: 'Important task with notes',
                kanbanOrder: 0,
                createdDate: new Date('2024-01-01').toISOString(),
                attachments: [{ name: 'file.pdf', url: 'http://example.com/file.pdf' }],
                updatedAt: new Date('2024-01-10').toISOString(),
            },
            {
                id: 'task-2',
                title: 'Subtask',
                isChecked: true,
                priority: 4,
                isRecurring: false,
                dueDate: null,
                projectId: 'project-1',
                sectionId: 'section-1',
                parentId: 'task-1',
                tags: [],
                kanbanOrder: 1,
                createdDate: new Date('2024-01-02').toISOString(),
                attachments: [],
                updatedAt: new Date('2024-01-10').toISOString(),
            }
        ];

        const testProjects = [
            {
                id: 'project-1',
                name: 'Work Project',
                color: '#ff0000',
                parentId: null,
                sortOrder: 0,
                createdDate: new Date('2024-01-01').toISOString(),
                updatedAt: new Date('2024-01-10').toISOString(),
            },
            {
                id: 'project-2',
                name: 'Personal Project',
                color: '#00ff00',
                parentId: null,
                sortOrder: 1,
                createdDate: new Date('2024-01-01').toISOString(),
                updatedAt: new Date('2024-01-10').toISOString(),
            }
        ];

        const testProjectGroups = [
            {
                id: 'group-1',
                name: 'Work Groups',
                isCollapsed: false,
                sortOrder: 0,
                createdDate: new Date('2024-01-01').toISOString(),
                updatedAt: new Date('2024-01-10').toISOString(),
            }
        ];

        const testSections = [
            {
                id: 'section-1',
                name: 'In Progress',
                projectId: 'project-1',
                sortOrder: 0,
                createdDate: new Date('2024-01-01').toISOString(),
                updatedAt: new Date('2024-01-10').toISOString(),
            },
            {
                id: 'section-2',
                name: 'Completed',
                projectId: 'project-1',
                sortOrder: 1,
                createdDate: new Date('2024-01-01').toISOString(),
                updatedAt: new Date('2024-01-10').toISOString(),
            }
        ];

        // Save test data
        for (const task of testTasks) await activeAdapter.saveTask(task);
        for (const project of testProjects) await activeAdapter.saveProject(project);
        for (const group of testProjectGroups) await activeAdapter.saveProjectGroup(group);
        for (const section of testSections) await activeAdapter.saveSection(section);

        // Export
        await DataService.exportJSON();

        // Verify export was called
        expect(createdBlobs.length).toBeGreaterThan(0);
        
        // Parse exported data
        const exportedData = JSON.parse(await createdBlobs[0].blob.text());
        
        expect(exportedData.version).toBe(1);
        expect(exportedData.timestamp).toBeDefined();
        expect(exportedData.tasks).toHaveLength(2);
        // Inbox project is always present, so we expect at least 2 (our test projects + inbox)
        expect(exportedData.projects.length).toBeGreaterThanOrEqual(2);
        expect(exportedData.projectGroups).toHaveLength(1);
        expect(exportedData.sections).toHaveLength(2);
        
        // Verify task data integrity
        const exportedTask1 = exportedData.tasks.find((t: any) => t.id === 'task-1');
        expect(exportedTask1.title).toBe('Task with all fields');
        expect(exportedTask1.priority).toBe(1);
        expect(exportedTask1.isRecurring).toBe(true);
        expect(exportedTask1.recurrenceRule.frequency).toBe('daily');
        expect(exportedTask1.tags).toEqual(['urgent', 'work']);
        expect(exportedTask1.attachments).toHaveLength(1);
    });

    it('exports empty data correctly', async () => {
        const { DataService } = await import('../DataService');

        await DataService.exportJSON();

        expect(createdBlobs.length).toBeGreaterThan(0);
        const exportedData = JSON.parse(await createdBlobs[0].blob.text());
        
        // Tasks, sections, groups should be empty, but inbox project always exists
        expect(exportedData.tasks).toEqual([]);
        expect(exportedData.sections).toEqual([]);
        expect(exportedData.projectGroups).toEqual([]);
        // Inbox project is always present
        expect(exportedData.projects.length).toBeGreaterThanOrEqual(1);
    });

    it('exports tasks with special characters in titles', async () => {
        const { DataService } = await import('../DataService');
        const { activeAdapter } = await import('../Adapter');

        const specialTasks = [
            { id: 's1', title: 'Task with "quotes"', isChecked: false, priority: 4, isRecurring: false, kanbanOrder: 0, createdDate: new Date().toISOString(), attachments: [], updatedAt: new Date().toISOString() },
            { id: 's2', title: 'Task with <html> tags', isChecked: false, priority: 4, isRecurring: false, kanbanOrder: 1, createdDate: new Date().toISOString(), attachments: [], updatedAt: new Date().toISOString() },
            { id: 's3', title: 'Task with emoji 🎉', isChecked: false, priority: 4, isRecurring: false, kanbanOrder: 2, createdDate: new Date().toISOString(), attachments: [], updatedAt: new Date().toISOString() },
            { id: 's4', title: 'Task with newline\nbreak', isChecked: false, priority: 4, isRecurring: false, kanbanOrder: 3, createdDate: new Date().toISOString(), attachments: [], updatedAt: new Date().toISOString() },
            { id: 's5', title: 'Task with unicode 日本語', isChecked: false, priority: 4, isRecurring: false, kanbanOrder: 4, createdDate: new Date().toISOString(), attachments: [], updatedAt: new Date().toISOString() }
        ];

        for (const task of specialTasks) await activeAdapter.saveTask(task);

        await DataService.exportJSON();
        const exportedData = JSON.parse(await createdBlobs[0].blob.text());

        expect(exportedData.tasks).toHaveLength(5);
        expect(exportedData.tasks.find((t: any) => t.id === 's1').title).toBe('Task with "quotes"');
        expect(exportedData.tasks.find((t: any) => t.id === 's3').title).toBe('Task with emoji 🎉');
        expect(exportedData.tasks.find((t: any) => t.id === 's5').title).toBe('Task with unicode 日本語');
    });

    it('exports large dataset efficiently', async () => {
        const { DataService } = await import('../DataService');
        const { activeAdapter } = await import('../Adapter');

        // Create 1000 tasks
        const largeTaskSet = Array.from({ length: 1000 }, (_, i) => ({
            id: `task-${i}`,
            title: `Task ${i}`,
            isChecked: i % 2 === 0,
            priority: (i % 4) + 1,
            isRecurring: false,
            kanbanOrder: i,
            createdDate: new Date().toISOString(),
            attachments: [],
            updatedAt: new Date().toISOString(),
        }));

        for (const task of largeTaskSet) await activeAdapter.saveTask(task);

        await DataService.exportJSON();
        const exportedData = JSON.parse(await createdBlobs[0].blob.text());

        expect(exportedData.tasks).toHaveLength(1000);
        expect(exportedData.tasks[0].id).toBe('task-0');
        expect(exportedData.tasks[999].id).toBe('task-999');
    });

    it('exports all priority levels correctly', async () => {
        const { DataService } = await import('../DataService');
        const { activeAdapter } = await import('../Adapter');

        const priorityTasks = [
            { id: 'p1', title: 'P1', priority: 1, isChecked: false, isRecurring: false, kanbanOrder: 0, createdDate: new Date().toISOString(), attachments: [], updatedAt: new Date().toISOString() },
            { id: 'p2', title: 'P2', priority: 2, isChecked: false, isRecurring: false, kanbanOrder: 1, createdDate: new Date().toISOString(), attachments: [], updatedAt: new Date().toISOString() },
            { id: 'p3', title: 'P3', priority: 3, isChecked: false, isRecurring: false, kanbanOrder: 2, createdDate: new Date().toISOString(), attachments: [], updatedAt: new Date().toISOString() },
            { id: 'p4', title: 'P4', priority: 4, isChecked: false, isRecurring: false, kanbanOrder: 3, createdDate: new Date().toISOString(), attachments: [], updatedAt: new Date().toISOString() }
        ];

        for (const task of priorityTasks) await activeAdapter.saveTask(task);

        await DataService.exportJSON();
        const exportedData = JSON.parse(await createdBlobs[0].blob.text());

        expect(exportedData.tasks.find((t: any) => t.id === 'p1').priority).toBe(1);
        expect(exportedData.tasks.find((t: any) => t.id === 'p2').priority).toBe(2);
        expect(exportedData.tasks.find((t: any) => t.id === 'p3').priority).toBe(3);
        expect(exportedData.tasks.find((t: any) => t.id === 'p4').priority).toBe(4);
    });

    it('exports recurring tasks with all recurrence patterns', async () => {
        const { DataService } = await import('../DataService');
        const { activeAdapter } = await import('../Adapter');

        const recurringTasks = [
            { id: 'r1', title: 'Daily', isRecurring: true, recurrenceRule: { frequency: 'daily', interval: 1 }, isChecked: false, priority: 4, kanbanOrder: 0, createdDate: new Date().toISOString(), attachments: [], updatedAt: new Date().toISOString() },
            { id: 'r2', title: 'Weekly', isRecurring: true, recurrenceRule: { frequency: 'weekly', interval: 1 }, isChecked: false, priority: 4, kanbanOrder: 1, createdDate: new Date().toISOString(), attachments: [], updatedAt: new Date().toISOString() },
            { id: 'r3', title: 'Monthly', isRecurring: true, recurrenceRule: { frequency: 'monthly', interval: 1 }, isChecked: false, priority: 4, kanbanOrder: 2, createdDate: new Date().toISOString(), attachments: [], updatedAt: new Date().toISOString() },
            { id: 'r4', title: 'Yearly', isRecurring: true, recurrenceRule: { frequency: 'yearly', interval: 1 }, isChecked: false, priority: 4, kanbanOrder: 3, createdDate: new Date().toISOString(), attachments: [], updatedAt: new Date().toISOString() }
        ];

        for (const task of recurringTasks) await activeAdapter.saveTask(task);

        await DataService.exportJSON();
        const exportedData = JSON.parse(await createdBlobs[0].blob.text());

        expect(exportedData.tasks.find((t: any) => t.id === 'r1').recurrenceRule.frequency).toBe('daily');
        expect(exportedData.tasks.find((t: any) => t.id === 'r2').recurrenceRule.frequency).toBe('weekly');
        expect(exportedData.tasks.find((t: any) => t.id === 'r3').recurrenceRule.frequency).toBe('monthly');
        expect(exportedData.tasks.find((t: any) => t.id === 'r4').recurrenceRule.frequency).toBe('yearly');
    });
});

describe('DataService — Import JSON Complex Data', () => {
    beforeEach(() => {
        localStorage.clear();
        reloadCalls.length = 0;
    });

    it('imports complex nested data structure', async () => {
        const { DataService } = await import('../DataService');
        const { activeAdapter } = await import('../Adapter');

        const complexData = {
            version: 1,
            timestamp: new Date().toISOString(),
            tasks: [
                {
                    id: 'import-1',
                    title: 'Complex imported task',
                    isChecked: false,
                    priority: 1,
                    isRecurring: true,
                    recurrenceRule: { frequency: 'weekly', interval: 2, daysOfWeek: [1, 3, 5] },
                    dueDate: new Date('2024-06-15').toISOString(),
                    dueTime: '09:00',
                    projectId: 'import-project-1',
                    sectionId: 'import-section-1',
                    parentId: null,
                    tags: ['imported', 'priority'],
                    notes: 'Notes from import',
                    kanbanOrder: 0,
                    createdDate: new Date('2024-01-01').toISOString(),
                    attachments: [
                        { name: 'doc.pdf', url: 'http://example.com/doc.pdf', size: 1024 },
                        { name: 'image.png', url: 'http://example.com/img.png', size: 2048 }
                    ],
                    updatedAt: new Date('2024-01-10').toISOString(),
                },
                {
                    id: 'import-2',
                    title: 'Subtask of imported',
                    isChecked: true,
                    priority: 4,
                    isRecurring: false,
                    parentId: 'import-1',
                    tags: [],
                    kanbanOrder: 0,
                    createdDate: new Date('2024-01-02').toISOString(),
                    attachments: [],
                    updatedAt: new Date('2024-01-10').toISOString(),
                }
            ],
            projects: [
                {
                    id: 'import-project-1',
                    name: 'Imported Project',
                    color: '#ff6600',
                    parentId: null,
                    sortOrder: 0,
                    createdDate: new Date('2024-01-01').toISOString(),
                    updatedAt: new Date('2024-01-10').toISOString(),
                }
            ],
            projectGroups: [
                {
                    id: 'import-group-1',
                    name: 'Imported Group',
                    isCollapsed: false,
                    sortOrder: 0,
                    createdDate: new Date('2024-01-01').toISOString(),
                    updatedAt: new Date('2024-01-10').toISOString(),
                }
            ],
            sections: [
                {
                    id: 'import-section-1',
                    name: 'Imported Section',
                    projectId: 'import-project-1',
                    sortOrder: 0,
                    createdDate: new Date('2024-01-01').toISOString(),
                    updatedAt: new Date('2024-01-10').toISOString(),
                }
            ]
        };

        const file = new File([JSON.stringify(complexData)], 'import.json', { type: 'application/json' });
        const result = await DataService.importJSON(file);

        expect(result).toBe(true);

        // Verify imported data
        const importedTasks = await activeAdapter.getTasks();
        expect(importedTasks).toHaveLength(2);
        
        const task1 = importedTasks.find(t => t.id === 'import-1');
        expect(task1).toBeDefined();
        expect(task1?.title).toBe('Complex imported task');
        expect(task1?.priority).toBe(1);
        expect(task1?.isRecurring).toBe(true);
        expect(task1?.recurrenceRule?.frequency).toBe('weekly');
        expect(task1?.recurrenceRule?.interval).toBe(2);
        expect(task1?.tags).toEqual(['imported', 'priority']);
        expect(task1?.attachments).toHaveLength(2);

        const task2 = importedTasks.find(t => t.id === 'import-2');
        expect(task2?.parentId).toBe('import-1');
        expect(task2?.isChecked).toBe(true);
    });

    it('imports data with missing optional fields', async () => {
        const { DataService } = await import('../DataService');
        const { activeAdapter } = await import('../Adapter');

        const minimalData = {
            tasks: [
                { id: 'min-1', title: 'Minimal task', isChecked: false, priority: 4, isRecurring: false, kanbanOrder: 0, createdDate: new Date().toISOString(), attachments: [], updatedAt: new Date().toISOString() },
                { id: 'min-2', title: 'No due date', isChecked: false, priority: 3, isRecurring: false, kanbanOrder: 1, createdDate: new Date().toISOString(), attachments: [], updatedAt: new Date().toISOString() },
                { id: 'min-3', title: 'No project', isChecked: false, priority: 2, isRecurring: false, kanbanOrder: 2, createdDate: new Date().toISOString(), attachments: [], updatedAt: new Date().toISOString() }
            ],
            projects: [],
            projectGroups: [],
            sections: []
        };

        const file = new File([JSON.stringify(minimalData)], 'minimal.json', { type: 'application/json' });
        const result = await DataService.importJSON(file);

        expect(result).toBe(true);
        
        const tasks = await activeAdapter.getTasks();
        expect(tasks).toHaveLength(3);
    });

    it('imports data with null values correctly', async () => {
        const { DataService } = await import('../DataService');
        const { activeAdapter } = await import('../Adapter');

        const nullData = {
            tasks: [
                { id: 'null-1', title: 'Null fields', isChecked: false, priority: 4, isRecurring: false, dueDate: null, dueTime: null, projectId: null, sectionId: null, parentId: null, tags: null, notes: null, kanbanOrder: 0, createdDate: new Date().toISOString(), attachments: [], updatedAt: new Date().toISOString() }
            ],
            projects: [],
            projectGroups: [],
            sections: []
        };

        const file = new File([JSON.stringify(nullData)], 'null.json', { type: 'application/json' });
        const result = await DataService.importJSON(file);

        expect(result).toBe(true);
        
        const tasks = await activeAdapter.getTasks();
        expect(tasks).toHaveLength(1);
        expect(tasks[0].dueDate).toBeNull();
    });

    it('handles import with invalid JSON gracefully', async () => {
        const { DataService } = await import('../DataService');

        const invalidFile = new File(['{ invalid json content'], 'invalid.json', { type: 'application/json' });
        const result = await DataService.importJSON(invalidFile);

        expect(result).toBe(false);
    });

    it('handles import with empty file', async () => {
        const { DataService } = await import('../DataService');

        const emptyFile = new File([''], 'empty.json', { type: 'application/json' });
        const result = await DataService.importJSON(emptyFile);

        expect(result).toBe(false);
    });

    it('handles import with missing required arrays', async () => {
        const { DataService } = await import('../DataService');

        const incompleteData = {
            version: 1,
            timestamp: new Date().toISOString()
            // Missing tasks, projects, etc.
        };

        const file = new File([JSON.stringify(incompleteData)], 'incomplete.json', { type: 'application/json' });
        const result = await DataService.importJSON(file);

        expect(result).toBe(true); // Should not fail, just skip missing arrays
    });

    it('imports tasks with all date formats', async () => {
        const { DataService } = await import('../DataService');
        const { activeAdapter } = await import('../Adapter');

        const dateData = {
            tasks: [
                { id: 'd1', title: 'ISO date', dueDate: '2024-12-25T00:00:00.000Z', isChecked: false, priority: 4, isRecurring: false, kanbanOrder: 0, createdDate: new Date().toISOString(), attachments: [], updatedAt: new Date().toISOString() },
                { id: 'd2', title: 'Date only', dueDate: '2024-06-15', isChecked: false, priority: 4, isRecurring: false, kanbanOrder: 1, createdDate: new Date().toISOString(), attachments: [], updatedAt: new Date().toISOString() },
                { id: 'd3', title: 'Timestamp', dueDate: new Date('2024-01-01').getTime().toString(), isChecked: false, priority: 4, isRecurring: false, kanbanOrder: 2, createdDate: new Date().toISOString(), attachments: [], updatedAt: new Date().toISOString() }
            ],
            projects: [],
            projectGroups: [],
            sections: []
        };

        const file = new File([JSON.stringify(dateData)], 'dates.json', { type: 'application/json' });
        const result = await DataService.importJSON(file);

        expect(result).toBe(true);
        const tasks = await activeAdapter.getTasks();
        expect(tasks).toHaveLength(3);
    });

    it('imports deeply nested project hierarchy', async () => {
        const { DataService } = await import('../DataService');
        const { activeAdapter } = await import('../Adapter');

        const hierarchyData = {
            tasks: [],
            projects: [
                { id: 'root', name: 'Root', parentId: null, color: '#ff0000', sortOrder: 0, createdDate: new Date().toISOString(), updatedAt: new Date().toISOString() },
                { id: 'child1', name: 'Child 1', parentId: 'root', color: '#00ff00', sortOrder: 0, createdDate: new Date().toISOString(), updatedAt: new Date().toISOString() },
                { id: 'child2', name: 'Child 2', parentId: 'root', color: '#0000ff', sortOrder: 1, createdDate: new Date().toISOString(), updatedAt: new Date().toISOString() },
                { id: 'grandchild', name: 'Grandchild', parentId: 'child1', color: '#ffff00', sortOrder: 0, createdDate: new Date().toISOString(), updatedAt: new Date().toISOString() }
            ],
            projectGroups: [],
            sections: []
        };

        const file = new File([JSON.stringify(hierarchyData)], 'hierarchy.json', { type: 'application/json' });
        const result = await DataService.importJSON(file);

        expect(result).toBe(true);
        
        const projects = await activeAdapter.getProjects();
        // Note: inbox project is always present by default
        expect(projects.length).toBeGreaterThanOrEqual(4);
        expect(projects.find(p => p.id === 'grandchild')?.parentId).toBe('child1');
    });

    it('imports multiple sections per project', async () => {
        const { DataService } = await import('../DataService');
        const { activeAdapter } = await import('../Adapter');

        const sectionsData = {
            tasks: [],
            projects: [
                { id: 'proj-1', name: 'Multi-section Project', parentId: null, color: '#ff0000', sortOrder: 0, createdDate: new Date().toISOString(), updatedAt: new Date().toISOString() }
            ],
            projectGroups: [],
            sections: [
                { id: 'sec-1', name: 'Backlog', projectId: 'proj-1', sortOrder: 0, createdDate: new Date().toISOString(), updatedAt: new Date().toISOString() },
                { id: 'sec-2', name: 'In Progress', projectId: 'proj-1', sortOrder: 1, createdDate: new Date().toISOString(), updatedAt: new Date().toISOString() },
                { id: 'sec-3', name: 'Review', projectId: 'proj-1', sortOrder: 2, createdDate: new Date().toISOString(), updatedAt: new Date().toISOString() },
                { id: 'sec-4', name: 'Done', projectId: 'proj-1', sortOrder: 3, createdDate: new Date().toISOString(), updatedAt: new Date().toISOString() }
            ]
        };

        const file = new File([JSON.stringify(sectionsData)], 'sections.json', { type: 'application/json' });
        const result = await DataService.importJSON(file);

        expect(result).toBe(true);
        
        const sections = await activeAdapter.getSections();
        expect(sections).toHaveLength(4);
        expect(sections.filter(s => s.projectId === 'proj-1')).toHaveLength(4);
    });
});

describe('DataService — Export/Import Roundtrip', () => {
    beforeEach(() => {
        localStorage.clear();
        reloadCalls.length = 0;
        createdBlobs.length = 0;
        
        vi.spyOn(URL, 'createObjectURL').mockImplementation((blob) => {
            createdBlobs.push({ blob: blob as Blob, filename: 'test.json' });
            return 'mock-url';
        });
        vi.spyOn(URL, 'revokeObjectURL').mockImplementation(() => {});
    });

    it('preserves all data through export/import roundtrip', async () => {
        const { DataService } = await import('../DataService');
        const { activeAdapter } = await import('../Adapter');

        // Create comprehensive test data
        const originalData = {
            tasks: [
                {
                    id: 'round-1',
                    title: 'Roundtrip Task',
                    isChecked: false,
                    priority: 2,
                    isRecurring: true,
                    recurrenceRule: { frequency: 'weekly', interval: 1 },
                    dueDate: new Date('2024-12-25').toISOString(),
                    dueTime: '10:00',
                    projectId: 'round-proj',
                    sectionId: 'round-sec',
                    parentId: null,
                    tags: ['test', 'roundtrip'],
                    notes: 'Testing roundtrip',
                    kanbanOrder: 0,
                    createdDate: new Date('2024-01-01').toISOString(),
                    attachments: [{ name: 'test.txt', url: 'http://example.com/test.txt' }],
                    updatedAt: new Date('2024-01-10').toISOString(),
                }
            ],
            projects: [
                { id: 'round-proj', name: 'Roundtrip Project', parentId: null, color: '#123456', sortOrder: 0, createdDate: new Date('2024-01-01').toISOString(), updatedAt: new Date('2024-01-10').toISOString() }
            ],
            projectGroups: [
                { id: 'round-group', name: 'Roundtrip Group', isCollapsed: false, sortOrder: 0, createdDate: new Date('2024-01-01').toISOString(), updatedAt: new Date('2024-01-10').toISOString() }
            ],
            sections: [
                { id: 'round-sec', name: 'Roundtrip Section', projectId: 'round-proj', sortOrder: 0, createdDate: new Date('2024-01-01').toISOString(), updatedAt: new Date('2024-01-10').toISOString() }
            ]
        };

        // Save original data
        for (const task of originalData.tasks) await activeAdapter.saveTask(task);
        for (const project of originalData.projects) await activeAdapter.saveProject(project);
        for (const group of originalData.projectGroups) await activeAdapter.saveProjectGroup(group);
        for (const section of originalData.sections) await activeAdapter.saveSection(section);

        // Export
        await DataService.exportJSON();
        const exportedData = JSON.parse(await createdBlobs[0].blob.text());

        // Clear data
        localStorage.clear();

        // Import
        const file = new File([JSON.stringify(exportedData)], 'roundtrip.json', { type: 'application/json' });
        await DataService.importJSON(file);

        // Verify imported data matches original
        const importedTasks = await activeAdapter.getTasks();
        expect(importedTasks).toHaveLength(1);
        expect(importedTasks[0].title).toBe('Roundtrip Task');
        expect(importedTasks[0].priority).toBe(2);
        expect(importedTasks[0].isRecurring).toBe(true);
        expect(importedTasks[0].tags).toEqual(['test', 'roundtrip']);
        expect(importedTasks[0].attachments).toHaveLength(1);

        const importedProjects = await activeAdapter.getProjects();
        // Inbox project is always present, so we expect at least 1 (our imported project)
        expect(importedProjects.length).toBeGreaterThanOrEqual(1);
        expect(importedProjects.find(p => p.name === 'Roundtrip Project')).toBeDefined();

        const importedSections = await activeAdapter.getSections();
        expect(importedSections).toHaveLength(1);
        expect(importedSections[0].name).toBe('Roundtrip Section');
    });

    it('handles empty data roundtrip', async () => {
        const { DataService } = await import('../DataService');
        const { activeAdapter } = await import('../Adapter');

        // Export empty data
        await DataService.exportJSON();
        const exportedData = JSON.parse(await createdBlobs[0].blob.text());

        // Clear and import
        localStorage.clear();
        const file = new File([JSON.stringify(exportedData)], 'empty.json', { type: 'application/json' });
        await DataService.importJSON(file);

        // Verify still empty
        const tasks = await activeAdapter.getTasks();
        expect(tasks).toHaveLength(0);
    });
});

describe('DataService — Error Handling', () => {
    beforeEach(() => {
        localStorage.clear();
    });

    it('handles corrupted export data during import', async () => {
        const { DataService } = await import('../DataService');

        const corruptedData = {
            tasks: null, // Should be array
            projects: "not an array",
            projectGroups: 123,
            sections: {}
        };

        const file = new File([JSON.stringify(corruptedData)], 'corrupted.json', { type: 'application/json' });
        const result = await DataService.importJSON(file);

        // Should handle gracefully (not crash)
        expect(result).toBe(true);
    });

    it('handles very large import file', async () => {
        const { DataService } = await import('../DataService');
        const { activeAdapter } = await import('../Adapter');

        // Clear first to avoid conflicts
        localStorage.clear();

        const largeData = {
            tasks: Array.from({ length: 500 }, (_, i) => ({
                id: `large-${i}`,
                title: `Large task ${i}`,
                isChecked: false,
                priority: 4,
                isRecurring: false,
                kanbanOrder: i,
                createdDate: new Date().toISOString(),
                attachments: [],
                updatedAt: new Date().toISOString(),
            })),
            projects: [],
            projectGroups: [],
            sections: []
        };

        const file = new File([JSON.stringify(largeData)], 'large.json', { type: 'application/json' });
        const result = await DataService.importJSON(file);

        expect(result).toBe(true);
        
        // Verify some tasks were imported
        const tasks = await activeAdapter.getTasks();
        expect(tasks.length).toBeGreaterThan(0);
    }, 30000);

    it('handles file read errors', async () => {
        const { DataService } = await import('../DataService');

        // Create a file that will fail to read
        const badFile = new File([], 'empty.json', { type: 'application/json' });
        const result = await DataService.importJSON(badFile);

        expect(result).toBe(false);
    });
});
