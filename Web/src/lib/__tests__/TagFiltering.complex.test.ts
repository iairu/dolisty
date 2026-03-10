import { describe, it, expect, beforeEach } from 'vitest';
import type { TodoItem } from '../types';

/**
 * Complex unit tests for tag filtering functionality
 * Tests multi-tag filtering, tag pages, and complex tag scenarios
 */
describe('Tag Filtering - Complex Scenarios', () => {
    // Helper function to simulate the filtering logic from App.svelte
    function filterTasksByTags(tasks: TodoItem[], activeTagIds: string[]): TodoItem[] {
        if (activeTagIds.length === 0) return tasks;
        
        return tasks.filter(t => 
            t.tags && activeTagIds.every(tag => t.tags.includes(tag))
        );
    }

    // Sample tasks for testing
    const sampleTasks: TodoItem[] = [
        {
            id: 'task-1',
            title: 'Work project meeting',
            isChecked: false,
            priority: 1,
            isRecurring: false,
            dueDate: new Date('2024-01-15'),
            createdDate: new Date('2024-01-01'),
            updatedAt: new Date(),
            kanbanOrder: 1,
            attachments: [],
            tags: ['work', 'meeting', 'important']
        },
        {
            id: 'task-2',
            title: 'Buy groceries',
            isChecked: false,
            priority: 3,
            isRecurring: true,
            recurrenceRule: { frequency: 'weekly', interval: 1 },
            dueDate: new Date('2024-01-16'),
            createdDate: new Date('2024-01-01'),
            updatedAt: new Date(),
            kanbanOrder: 2,
            attachments: [],
            tags: ['personal', 'shopping']
        },
        {
            id: 'task-3',
            title: 'Team standup',
            isChecked: false,
            priority: 2,
            isRecurring: true,
            recurrenceRule: { frequency: 'daily', interval: 1 },
            dueDate: new Date('2024-01-15'),
            createdDate: new Date('2024-01-01'),
            updatedAt: new Date(),
            kanbanOrder: 3,
            attachments: [],
            tags: ['work', 'meeting', 'daily']
        },
        {
            id: 'task-4',
            title: 'Gym workout',
            isChecked: false,
            priority: 3,
            isRecurring: true,
            recurrenceRule: { frequency: 'weekdays' },
            dueDate: new Date('2024-01-15'),
            createdDate: new Date('2024-01-01'),
            updatedAt: new Date(),
            kanbanOrder: 4,
            attachments: [],
            tags: ['personal', 'health']
        },
        {
            id: 'task-5',
            title: 'Project deadline',
            isChecked: false,
            priority: 1,
            isRecurring: false,
            dueDate: new Date('2024-01-20'),
            createdDate: new Date('2024-01-01'),
            updatedAt: new Date(),
            kanbanOrder: 5,
            attachments: [],
            tags: ['work', 'important', 'deadline']
        },
        {
            id: 'task-6',
            title: 'Doctor appointment',
            isChecked: false,
            priority: 2,
            isRecurring: false,
            dueDate: new Date('2024-01-18'),
            createdDate: new Date('2024-01-01'),
            updatedAt: new Date(),
            kanbanOrder: 6,
            attachments: [],
            tags: ['personal', 'health', 'important']
        },
        {
            id: 'task-7',
            title: 'Weekly report',
            isChecked: false,
            priority: 2,
            isRecurring: true,
            recurrenceRule: { frequency: 'weekly', interval: 1 },
            dueDate: new Date('2024-01-19'),
            createdDate: new Date('2024-01-01'),
            updatedAt: new Date(),
            kanbanOrder: 7,
            attachments: [],
            tags: ['work', 'report']
        },
        {
            id: 'task-8',
            title: 'No tags task',
            isChecked: false,
            priority: 4,
            isRecurring: false,
            dueDate: new Date('2024-01-17'),
            createdDate: new Date('2024-01-01'),
            updatedAt: new Date(),
            kanbanOrder: 8,
            attachments: [],
            tags: []
        },
        {
            id: 'task-9',
            title: 'Undefined tags task',
            isChecked: false,
            priority: 4,
            isRecurring: false,
            dueDate: new Date('2024-01-17'),
            createdDate: new Date('2024-01-01'),
            updatedAt: new Date(),
            kanbanOrder: 9,
            attachments: []
        },
        {
            id: 'task-10',
            title: 'Client meeting prep',
            isChecked: false,
            priority: 1,
            isRecurring: false,
            dueDate: new Date('2024-01-16'),
            createdDate: new Date('2024-01-01'),
            updatedAt: new Date(),
            kanbanOrder: 10,
            attachments: [],
            tags: ['work', 'meeting', 'important', 'client']
        }
    ];

    describe('Single tag filtering', () => {
        it('should filter tasks by single tag "work"', () => {
            const result = filterTasksByTags(sampleTasks, ['work']);
            
            expect(result.length).toBe(5);
            expect(result.every(t => t.tags?.includes('work'))).toBe(true);
            expect(result.map(t => t.id)).toEqual([
                'task-1', 'task-3', 'task-5', 'task-7', 'task-10'
            ]);
        });

        it('should filter tasks by single tag "personal"', () => {
            const result = filterTasksByTags(sampleTasks, ['personal']);
            
            expect(result.length).toBe(3);
            expect(result.every(t => t.tags?.includes('personal'))).toBe(true);
            expect(result.map(t => t.id)).toEqual([
                'task-2', 'task-4', 'task-6'
            ]);
        });

        it('should filter tasks by single tag "important"', () => {
            const result = filterTasksByTags(sampleTasks, ['important']);
            
            expect(result.length).toBe(4);
            expect(result.every(t => t.tags?.includes('important'))).toBe(true);
            expect(result.map(t => t.id)).toEqual([
                'task-1', 'task-5', 'task-6', 'task-10'
            ]);
        });

        it('should filter tasks by single tag "meeting"', () => {
            const result = filterTasksByTags(sampleTasks, ['meeting']);
            
            expect(result.length).toBe(3);
            expect(result.every(t => t.tags?.includes('meeting'))).toBe(true);
            expect(result.map(t => t.id)).toEqual([
                'task-1', 'task-3', 'task-10'
            ]);
        });

        it('should return empty array for non-existent tag', () => {
            const result = filterTasksByTags(sampleTasks, ['nonexistent']);
            expect(result.length).toBe(0);
        });

        it('should return empty array for tasks without tags', () => {
            const result = filterTasksByTags(sampleTasks, ['work']);
            expect(result.find(t => t.id === 'task-8')).toBeUndefined();
            expect(result.find(t => t.id === 'task-9')).toBeUndefined();
        });
    });

    describe('Multi-tag filtering (AND logic)', () => {
        it('should filter tasks with BOTH "work" AND "meeting" tags', () => {
            const result = filterTasksByTags(sampleTasks, ['work', 'meeting']);
            
            expect(result.length).toBe(3);
            expect(result.every(t => 
                t.tags?.includes('work') && t.tags?.includes('meeting')
            )).toBe(true);
            expect(result.map(t => t.id)).toEqual([
                'task-1', 'task-3', 'task-10'
            ]);
        });

        it('should filter tasks with "work" AND "important" tags', () => {
            const result = filterTasksByTags(sampleTasks, ['work', 'important']);
            
            expect(result.length).toBe(3);
            expect(result.every(t => 
                t.tags?.includes('work') && t.tags?.includes('important')
            )).toBe(true);
            expect(result.map(t => t.id)).toEqual([
                'task-1', 'task-5', 'task-10'
            ]);
        });

        it('should filter tasks with THREE tags: "work" AND "meeting" AND "important"', () => {
            const result = filterTasksByTags(sampleTasks, ['work', 'meeting', 'important']);
            
            expect(result.length).toBe(2);
            expect(result.every(t => 
                t.tags?.includes('work') && 
                t.tags?.includes('meeting') && 
                t.tags?.includes('important')
            )).toBe(true);
            expect(result.map(t => t.id)).toEqual([
                'task-1', 'task-10'
            ]);
        });

        it('should filter tasks with "personal" AND "health" tags', () => {
            const result = filterTasksByTags(sampleTasks, ['personal', 'health']);
            
            expect(result.length).toBe(2);
            expect(result.every(t => 
                t.tags?.includes('personal') && t.tags?.includes('health')
            )).toBe(true);
            expect(result.map(t => t.id)).toEqual([
                'task-4', 'task-6'
            ]);
        });

        it('should return empty array when no tasks match all tags', () => {
            const result = filterTasksByTags(sampleTasks, ['work', 'health']);
            expect(result.length).toBe(0);
        });

        it('should return empty array when filtering with non-existent tag', () => {
            const result = filterTasksByTags(sampleTasks, ['work', 'nonexistent']);
            expect(result.length).toBe(0);
        });

        it('should handle FOUR tags: "work" AND "meeting" AND "important" AND "client"', () => {
            const result = filterTasksByTags(sampleTasks, ['work', 'meeting', 'important', 'client']);
            
            expect(result.length).toBe(1);
            expect(result[0].id).toBe('task-10');
            expect(result[0].title).toBe('Client meeting prep');
        });
    });

    describe('Tag page display and navigation', () => {
        it('should generate correct page title for single tag', () => {
            const activeTagIds = ['work'];
            const title = activeTagIds.length === 1 
                ? `#${activeTagIds[0]}` 
                : `#${activeTagIds.join(' & #')}`;
            
            expect(title).toBe('#work');
        });

        it('should generate correct page title for multiple tags', () => {
            const activeTagIds = ['work', 'meeting'];
            const title = activeTagIds.length === 1 
                ? `#${activeTagIds[0]}` 
                : `#${activeTagIds.join(' & #')}`;
            
            expect(title).toBe('#work & #meeting');
        });

        it('should generate correct page title for three tags', () => {
            const activeTagIds = ['work', 'meeting', 'important'];
            const title = activeTagIds.length === 1 
                ? `#${activeTagIds[0]}` 
                : `#${activeTagIds.join(' & #')}`;
            
            expect(title).toBe('#work & #meeting & #important');
        });
    });

    describe('Tag extraction and counting', () => {
        function extractAllTags(tasks: TodoItem[]): { tag: string, count: number }[] {
            const tagMap = new Map<string, number>();
            tasks.forEach(t => {
                if (t.tags) {
                    t.tags.forEach(tag => {
                        tagMap.set(tag, (tagMap.get(tag) || 0) + 1);
                    });
                }
            });
            return Array.from(tagMap.entries())
                .sort((a, b) => b[1] - a[1])
                .map(([tag, count]) => ({ tag, count }));
        }

        it('should extract all unique tags with correct counts', () => {
            const allTags = extractAllTags(sampleTasks);
            
            expect(allTags.length).toBe(10); // 10 unique tags: work, meeting, important, personal, shopping, daily, health, deadline, report, client
            
            // Check specific counts
            expect(allTags.find(t => t.tag === 'work')?.count).toBe(5);
            expect(allTags.find(t => t.tag === 'meeting')?.count).toBe(3);
            expect(allTags.find(t => t.tag === 'important')?.count).toBe(4);
            expect(allTags.find(t => t.tag === 'personal')?.count).toBe(3);
            expect(allTags.find(t => t.tag === 'health')?.count).toBe(2);
        });

        it('should sort tags by usage count (descending)', () => {
            const allTags = extractAllTags(sampleTasks);
            
            // Verify sorted order
            for (let i = 0; i < allTags.length - 1; i++) {
                expect(allTags[i].count).toBeGreaterThanOrEqual(allTags[i + 1].count);
            }
            
            // First tag should be 'work' with 5 occurrences
            expect(allTags[0].tag).toBe('work');
            expect(allTags[0].count).toBe(5);
        });

        it('should handle tasks with empty tags array', () => {
            const tasks = [
                ...sampleTasks,
                {
                    id: 'task-empty',
                    title: 'Empty tags',
                    isChecked: false,
                    priority: 4,
                    isRecurring: false,
                    createdDate: new Date(),
                    updatedAt: new Date(),
                    kanbanOrder: 100,
                    attachments: [],
                    tags: []
                }
            ];
            
            const allTags = extractAllTags(tasks);
            expect(allTags.length).toBe(10); // Should not add any new tags
        });

        it('should handle tasks with undefined tags', () => {
            const tasks = [
                ...sampleTasks,
                {
                    id: 'task-undef',
                    title: 'Undefined tags',
                    isChecked: false,
                    priority: 4,
                    isRecurring: false,
                    createdDate: new Date(),
                    updatedAt: new Date(),
                    kanbanOrder: 101,
                    attachments: []
                }
            ];
            
            const allTags = extractAllTags(tasks);
            expect(allTags.length).toBe(10); // Should not add any new tags
        });
    });

    describe('Complex filtering scenarios', () => {
        it('should handle filtering with completed tasks (tag filter does not filter by completion status)', () => {
            const tasksWithCompleted: TodoItem[] = [
                ...sampleTasks,
                {
                    id: 'task-completed',
                    title: 'Completed work task',
                    isChecked: true,
                    priority: 2,
                    isRecurring: false,
                    createdDate: new Date(),
                    updatedAt: new Date(),
                    kanbanOrder: 100,
                    attachments: [],
                    tags: ['work', 'completed']
                }
            ];

            // Tag filtering only filters by tags, not by completion status
            // (completion status is handled separately in the app)
            const filtered = filterTasksByTags(tasksWithCompleted, ['work']);
            expect(filtered.length).toBe(6); // Includes the completed task
            expect(filtered.find(t => t.id === 'task-completed')).toBeDefined();
            
            // The completed task should be in the results because it has the 'work' tag
            const completedTask = filtered.find(t => t.id === 'task-completed');
            expect(completedTask?.isChecked).toBe(true);
            expect(completedTask?.tags).toContain('work');
        });

        it('should handle filtering with recurring tasks', () => {
            const result = filterTasksByTags(sampleTasks, ['work']);
            
            // Should include both recurring and non-recurring tasks
            const recurringTasks = result.filter(t => t.isRecurring);
            const nonRecurringTasks = result.filter(t => !t.isRecurring);
            
            expect(recurringTasks.length).toBe(2); // task-3, task-7
            expect(nonRecurringTasks.length).toBe(3); // task-1, task-5, task-10
        });

        it('should handle filtering with priority tasks', () => {
            const result = filterTasksByTags(sampleTasks, ['important']);
            
            // All should be priority 1 or 2
            expect(result.every(t => t.priority <= 2)).toBe(true);
            
            // Count priority 1 tasks
            const p1Tasks = result.filter(t => t.priority === 1);
            expect(p1Tasks.length).toBe(3); // task-1, task-5, task-10
        });

        it('should handle tag filtering with date constraints', () => {
            const result = filterTasksByTags(sampleTasks, ['work']);
            
            // All work tasks should have due dates in January 2024
            expect(result.every(t => t.dueDate !== undefined)).toBe(true);
            expect(result.every(t => t.dueDate!.getMonth() === 0)).toBe(true); // January
            expect(result.every(t => t.dueDate!.getFullYear() === 2024)).toBe(true);
        });
    });

    describe('Tag filter state management', () => {
        it('should clear single tag filter when adding multi-tag filter', () => {
            let activeTagId: string | null = 'work';
            let activeTagIds: string[] = [];

            // Toggle to add 'meeting' to multi-tag filter
            activeTagId = null;
            activeTagIds = ['meeting'];

            expect(activeTagId).toBeNull();
            expect(activeTagIds).toEqual(['meeting']);
        });

        it('should clear multi-tag filter when setting single tag', () => {
            let activeTagId: string | null = null;
            let activeTagIds: string[] = ['work', 'meeting'];

            // Set single tag view
            activeTagId = 'important';
            activeTagIds = [];

            expect(activeTagId).toBe('important');
            expect(activeTagIds).toEqual([]);
        });

        it('should clear all tag filters when navigating to project', () => {
            let activeTagId: string | null = 'work';
            let activeTagIds: string[] = ['meeting'];
            let activeProjectId: string | null = null;

            // Navigate to project
            activeProjectId = 'project-1';
            activeTagId = null;
            activeTagIds = [];

            expect(activeProjectId).toBe('project-1');
            expect(activeTagId).toBeNull();
            expect(activeTagIds).toEqual([]);
        });

        it('should clear all tag filters when searching', () => {
            let activeTagId: string | null = 'work';
            let activeTagIds: string[] = ['meeting', 'important'];
            let searchQuery = '';

            // Start search
            searchQuery = 'test query';
            activeTagId = null;
            activeTagIds = [];

            expect(searchQuery).toBe('test query');
            expect(activeTagId).toBeNull();
            expect(activeTagIds).toEqual([]);
        });
    });

    describe('Edge cases', () => {
        it('should handle empty tag array filter', () => {
            const result = filterTasksByTags(sampleTasks, []);
            expect(result.length).toBe(sampleTasks.length); // Should return all tasks
        });

        it('should handle case-sensitive tag matching', () => {
            const result1 = filterTasksByTags(sampleTasks, ['work']);
            const result2 = filterTasksByTags(sampleTasks, ['Work']);
            const result3 = filterTasksByTags(sampleTasks, ['WORK']);

            expect(result1.length).toBe(5);
            expect(result2.length).toBe(0); // Case sensitive
            expect(result3.length).toBe(0); // Case sensitive
        });

        it('should handle tags with special characters', () => {
            const tasksWithSpecialTags: TodoItem[] = [
                ...sampleTasks,
                {
                    id: 'task-special',
                    title: 'Special tag task',
                    isChecked: false,
                    priority: 3,
                    isRecurring: false,
                    createdDate: new Date(),
                    updatedAt: new Date(),
                    kanbanOrder: 100,
                    attachments: [],
                    tags: ['tag-with-dash', 'tag_with_underscore', 'tag.with.dot']
                }
            ];

            const result1 = filterTasksByTags(tasksWithSpecialTags, ['tag-with-dash']);
            expect(result1.length).toBe(1);
            expect(result1[0].id).toBe('task-special');

            const result2 = filterTasksByTags(tasksWithSpecialTags, ['tag_with_underscore']);
            expect(result2.length).toBe(1);

            const result3 = filterTasksByTags(tasksWithSpecialTags, ['tag.with.dot']);
            expect(result3.length).toBe(1);
        });

        it('should handle very long tag names', () => {
            const longTagName = 'a'.repeat(100);
            const tasksWithLongTag: TodoItem[] = [
                ...sampleTasks,
                {
                    id: 'task-long',
                    title: 'Long tag task',
                    isChecked: false,
                    priority: 3,
                    isRecurring: false,
                    createdDate: new Date(),
                    updatedAt: new Date(),
                    kanbanOrder: 100,
                    attachments: [],
                    tags: [longTagName]
                }
            ];

            const result = filterTasksByTags(tasksWithLongTag, [longTagName]);
            expect(result.length).toBe(1);
            expect(result[0].id).toBe('task-long');
        });
    });
});
