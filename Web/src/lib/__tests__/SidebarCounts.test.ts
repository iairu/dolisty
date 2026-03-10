import { describe, it, expect } from 'vitest';
import type { TodoItem, Project, ProjectGroup } from '../types';

/**
 * Unit tests for sidebar count features:
 * - Tag counts
 * - Project counts
 * - Group counts
 */
describe('Sidebar Counts', () => {
    // Sample tasks for testing
    const createTask = (id: string, projectId?: string, tags?: string[], isChecked: boolean = false): TodoItem => ({
        id,
        title: `Task ${id}`,
        isChecked,
        priority: 2,
        isRecurring: false,
        createdDate: new Date('2024-01-01'),
        updatedAt: new Date(),
        kanbanOrder: 1,
        attachments: [],
        projectId,
        tags
    });

    const sampleTasks: TodoItem[] = [
        // Project A tasks
        createTask('task-1', 'project-a', ['urgent', 'work'], false),
        createTask('task-2', 'project-a', ['work'], false),
        createTask('task-3', 'project-a', ['urgent'], true), // completed
        createTask('task-4', 'project-a', [], false),
        
        // Project B tasks
        createTask('task-5', 'project-b', ['personal'], false),
        createTask('task-6', 'project-b', ['personal', 'health'], false),
        
        // Project C tasks (in Group 2)
        createTask('task-7', 'project-c', ['work'], false),
        createTask('task-8', 'project-c', ['work', 'urgent'], false),
        createTask('task-9', 'project-c', [], true), // completed
        
        // No project (inbox)
        createTask('task-10', undefined, ['inbox-tag'], false),
        createTask('task-11', 'inbox', ['inbox-tag'], false),
        
        // Task with duplicate tags
        createTask('task-12', 'project-a', ['urgent', 'urgent', 'work'], false),
    ];

    const sampleProjects: Project[] = [
        { id: 'project-a', name: 'Project A', color: '#FF0000', viewStyle: 'list', isFavorite: false, updatedAt: new Date() },
        { id: 'project-b', name: 'Project B', color: '#00FF00', viewStyle: 'list', isFavorite: false, updatedAt: new Date() },
        { id: 'project-c', name: 'Project C', color: '#0000FF', viewStyle: 'list', isFavorite: false, parentId: 'group-2', updatedAt: new Date() },
        { id: 'inbox', name: 'Inbox', color: '#808080', viewStyle: 'list', isFavorite: false, updatedAt: new Date() },
    ];

    const sampleProjectGroups: ProjectGroup[] = [
        { id: 'group-1', name: 'Group 1', sortOrder: 0, updatedAt: new Date() },
        { id: 'group-2', name: 'Group 2', sortOrder: 1, updatedAt: new Date() },
    ];

    describe('Tag Count Extraction', () => {
        function extractAllTags(tasks: TodoItem[]): { tag: string, count: number }[] {
            const tagMap = new Map<string, number>();
            tasks.forEach(t => {
                if (t.tags && t.tags.length > 0) {
                    // Deduplicate tags within each task
                    const uniqueTags = [...new Set(t.tags)];
                    uniqueTags.forEach(tag => {
                        tagMap.set(tag, (tagMap.get(tag) || 0) + 1);
                    });
                }
            });
            return Array.from(tagMap.entries())
                .sort((a, b) => b[1] - a[1])
                .map(([tag, count]) => ({ tag, count }));
        }

        it('should count tags correctly across all tasks', () => {
            const allTags = extractAllTags(sampleTasks);
            
            // 'work' appears in: task-1, task-2, task-7, task-8, task-12 = 5 tasks
            expect(allTags.find(t => t.tag === 'work')?.count).toBe(5);
            
            // 'urgent' appears in: task-1, task-3, task-8, task-12 = 4 tasks
            expect(allTags.find(t => t.tag === 'urgent')?.count).toBe(4);
            
            // 'personal' appears in: task-5, task-6 = 2 tasks
            expect(allTags.find(t => t.tag === 'personal')?.count).toBe(2);
            
            // 'health' appears in: task-6 = 1 task
            expect(allTags.find(t => t.tag === 'health')?.count).toBe(1);
            
            // 'inbox-tag' appears in: task-10, task-11 = 2 tasks
            expect(allTags.find(t => t.tag === 'inbox-tag')?.count).toBe(2);
        });

        it('should handle duplicate tags within a single task (count once per task)', () => {
            const allTags = extractAllTags(sampleTasks);
            
            // task-12 has ['urgent', 'urgent', 'work'] but should only count once for each tag
            // 'urgent' total: task-1, task-3, task-8, task-12 = 4 (not 5)
            expect(allTags.find(t => t.tag === 'urgent')?.count).toBe(4);
        });

        it('should handle tasks with empty tags array', () => {
            const tasks = [
                createTask('task-empty-1', 'project-a', [], false),
                createTask('task-empty-2', 'project-b', [], false),
            ];
            
            const allTags = extractAllTags(tasks);
            expect(allTags.length).toBe(0);
        });

        it('should handle tasks with undefined tags', () => {
            const tasks: TodoItem[] = [
                { ...createTask('task-undef-1', 'project-a'), tags: undefined },
                { ...createTask('task-undef-2', 'project-b'), tags: undefined },
            ];
            
            const allTags = extractAllTags(tasks);
            expect(allTags.length).toBe(0);
        });

        it('should sort tags by count descending', () => {
            const allTags = extractAllTags(sampleTasks);
            
            for (let i = 0; i < allTags.length - 1; i++) {
                expect(allTags[i].count).toBeGreaterThanOrEqual(allTags[i + 1].count);
            }
            
            // First tag should have highest count
            expect(allTags[0].tag).toBe('work');
            expect(allTags[0].count).toBe(5);
        });

        it('should count completed tasks in tag counts', () => {
            // Tag counts include all tasks regardless of completion status
            const allTags = extractAllTags(sampleTasks);
            
            // 'urgent' includes task-3 which is completed
            expect(allTags.find(t => t.tag === 'urgent')?.count).toBe(4);
        });

        it('should handle special characters in tags', () => {
            const tasks: TodoItem[] = [
                createTask('task-special-1', 'project-a', ['tag-with-dash'], false),
                createTask('task-special-2', 'project-a', ['tag_with_underscore'], false),
                createTask('task-special-3', 'project-a', ['tag.with.dot'], false),
                createTask('task-special-4', 'project-a', ['tag-with-dash'], false),
            ];
            
            const allTags = extractAllTags(tasks);
            expect(allTags.find(t => t.tag === 'tag-with-dash')?.count).toBe(2);
            expect(allTags.find(t => t.tag === 'tag_with_underscore')?.count).toBe(1);
            expect(allTags.find(t => t.tag === 'tag.with.dot')?.count).toBe(1);
        });

        it('should handle case-sensitive tags', () => {
            const tasks: TodoItem[] = [
                createTask('task-case-1', 'project-a', ['Work'], false),
                createTask('task-case-2', 'project-a', ['work'], false),
                createTask('task-case-3', 'project-a', ['WORK'], false),
            ];
            
            const allTags = extractAllTags(tasks);
            expect(allTags.length).toBe(3);
            expect(allTags.find(t => t.tag === 'Work')?.count).toBe(1);
            expect(allTags.find(t => t.tag === 'work')?.count).toBe(1);
            expect(allTags.find(t => t.tag === 'WORK')?.count).toBe(1);
        });
    });

    describe('Project Task Count', () => {
        function projectTaskCount(projectId: string, tasks: TodoItem[]): number {
            return tasks.filter(t => 
                t.projectId === projectId && 
                !t.parentId && 
                !t.isChecked
            ).length;
        }

        it('should count incomplete tasks for project-a', () => {
            const count = projectTaskCount('project-a', sampleTasks);
            // task-1, task-2, task-4, task-12 are incomplete (task-3 is completed)
            expect(count).toBe(4);
        });

        it('should count incomplete tasks for project-b', () => {
            const count = projectTaskCount('project-b', sampleTasks);
            // task-5, task-6 are incomplete
            expect(count).toBe(2);
        });

        it('should count incomplete tasks for project-c', () => {
            const count = projectTaskCount('project-c', sampleTasks);
            // task-7, task-8 are incomplete (task-9 is completed)
            expect(count).toBe(2);
        });

        it('should return 0 for project with no tasks', () => {
            const count = projectTaskCount('project-nonexistent', sampleTasks);
            expect(count).toBe(0);
        });

        it('should not count completed tasks', () => {
            const count = projectTaskCount('project-a', sampleTasks);
            // task-3 is completed, should not be counted
            expect(count).toBe(4); // Not 5
        });

        it('should not count subtasks (tasks with parentId)', () => {
            const tasks: TodoItem[] = [
                createTask('task-parent', 'project-a', [], false),
                { ...createTask('task-subtask', 'project-a', [], false), parentId: 'task-parent' },
            ];
            
            const count = projectTaskCount('project-a', tasks);
            expect(count).toBe(1); // Only the parent task
        });

        it('should handle inbox project', () => {
            const count = projectTaskCount('inbox', sampleTasks);
            // task-11 has projectId 'inbox'
            expect(count).toBe(1);
        });

        it('should handle undefined project (no project)', () => {
            const count = projectTaskCount(undefined, sampleTasks);
            // task-10 has undefined projectId
            expect(count).toBe(1);
        });
    });

    describe('Group Task Count', () => {
        function groupTaskCount(groupId: string, projects: Project[], tasks: TodoItem[]): number {
            const groupProjectIds = projects
                .filter(p => p.parentId === groupId)
                .map(p => p.id);

            return tasks.filter(t =>
                t.projectId &&
                groupProjectIds.includes(t.projectId) &&
                !t.parentId &&
                !t.isChecked
            ).length;
        }

        it('should count incomplete tasks for group-1', () => {
            // group-1 has no projects in our sample data
            const count = groupTaskCount('group-1', sampleProjects, sampleTasks);
            expect(count).toBe(0);
        });

        it('should count incomplete tasks for group-2', () => {
            // group-2 has project-c with 2 incomplete tasks (task-7, task-8)
            const count = groupTaskCount('group-2', sampleProjects, sampleTasks);
            expect(count).toBe(2);
        });

        it('should return 0 for non-existent group', () => {
            const count = groupTaskCount('nonexistent-group', sampleProjects, sampleTasks);
            expect(count).toBe(0);
        });

        it('should not count completed tasks in group', () => {
            // project-c has task-9 which is completed
            const count = groupTaskCount('group-2', sampleProjects, sampleTasks);
            expect(count).toBe(2); // Not 3
        });

        it('should sum task counts from ALL projects in a group', () => {
            // Create a group with 3 projects, each with different task counts
            const projects: Project[] = [
                { id: 'proj-1', name: 'Project 1', color: '#FF0000', viewStyle: 'list', isFavorite: false, parentId: 'test-group', updatedAt: new Date() },
                { id: 'proj-2', name: 'Project 2', color: '#00FF00', viewStyle: 'list', isFavorite: false, parentId: 'test-group', updatedAt: new Date() },
                { id: 'proj-3', name: 'Project 3', color: '#0000FF', viewStyle: 'list', isFavorite: false, parentId: 'test-group', updatedAt: new Date() },
            ];

            const tasks: TodoItem[] = [
                // Project 1: 3 incomplete tasks
                createTask('t1-1', 'proj-1', [], false),
                createTask('t1-2', 'proj-1', [], false),
                createTask('t1-3', 'proj-1', [], false),
                // Project 2: 2 incomplete tasks, 1 completed
                createTask('t2-1', 'proj-2', [], false),
                createTask('t2-2', 'proj-2', [], false),
                createTask('t2-3', 'proj-2', [], true),
                // Project 3: 4 incomplete tasks
                createTask('t3-1', 'proj-3', [], false),
                createTask('t3-2', 'proj-3', [], false),
                createTask('t3-3', 'proj-3', [], false),
                createTask('t3-4', 'proj-3', [], false),
                // Some tasks in other groups (should not be counted)
                createTask('other-1', 'other-proj', [], false),
            ];

            const count = groupTaskCount('test-group', projects, tasks);
            // proj-1: 3 + proj-2: 2 + proj-3: 4 = 9 total incomplete tasks
            expect(count).toBe(9);
        });

        it('should handle group where all tasks are completed', () => {
            const projects: Project[] = [
                { id: 'proj-1', name: 'Project 1', color: '#FF0000', viewStyle: 'list', isFavorite: false, parentId: 'test-group', updatedAt: new Date() },
            ];

            const tasks: TodoItem[] = [
                createTask('t1-1', 'proj-1', [], true),
                createTask('t1-2', 'proj-1', [], true),
                createTask('t1-3', 'proj-1', [], true),
            ];

            const count = groupTaskCount('test-group', projects, tasks);
            expect(count).toBe(0);
        });

        it('should handle group with projects having no tasks', () => {
            const projects: Project[] = [
                { id: 'proj-1', name: 'Project 1', color: '#FF0000', viewStyle: 'list', isFavorite: false, parentId: 'test-group', updatedAt: new Date() },
                { id: 'proj-2', name: 'Project 2', color: '#00FF00', viewStyle: 'list', isFavorite: false, parentId: 'test-group', updatedAt: new Date() },
                { id: 'proj-3', name: 'Project 3', color: '#0000FF', viewStyle: 'list', isFavorite: false, parentId: 'test-group', updatedAt: new Date() },
            ];

            const tasks: TodoItem[] = [
                // Only proj-2 has tasks
                createTask('t2-1', 'proj-2', [], false),
                createTask('t2-2', 'proj-2', [], false),
            ];

            const count = groupTaskCount('test-group', projects, tasks);
            expect(count).toBe(2);
        });

        it('should handle multiple groups and count correctly for each', () => {
            const projects: Project[] = [
                { id: 'proj-a1', name: 'Project A1', color: '#FF0000', viewStyle: 'list', isFavorite: false, parentId: 'group-a', updatedAt: new Date() },
                { id: 'proj-a2', name: 'Project A2', color: '#FF0000', viewStyle: 'list', isFavorite: false, parentId: 'group-a', updatedAt: new Date() },
                { id: 'proj-b1', name: 'Project B1', color: '#00FF00', viewStyle: 'list', isFavorite: false, parentId: 'group-b', updatedAt: new Date() },
                { id: 'proj-b2', name: 'Project B2', color: '#00FF00', viewStyle: 'list', isFavorite: false, parentId: 'group-b', updatedAt: new Date() },
            ];

            const tasks: TodoItem[] = [
                // Group A: 5 incomplete tasks total
                createTask('a1-1', 'proj-a1', [], false),
                createTask('a1-2', 'proj-a1', [], false),
                createTask('a2-1', 'proj-a2', [], false),
                createTask('a2-2', 'proj-a2', [], false),
                createTask('a2-3', 'proj-a2', [], false),
                // Group B: 3 incomplete tasks total
                createTask('b1-1', 'proj-b1', [], false),
                createTask('b2-1', 'proj-b2', [], false),
                createTask('b2-2', 'proj-b2', [], false),
            ];

            const countA = groupTaskCount('group-a', projects, tasks);
            const countB = groupTaskCount('group-b', projects, tasks);

            expect(countA).toBe(5);
            expect(countB).toBe(3);
        });

        it('should handle group with multiple projects', () => {
            const projects: Project[] = [
                ...sampleProjects,
                { id: 'project-d', name: 'Project D', color: '#FFFF00', viewStyle: 'list', isFavorite: false, parentId: 'group-2', updatedAt: new Date() },
            ];

            const tasks: TodoItem[] = [
                ...sampleTasks,
                createTask('task-13', 'project-d', [], false),
                createTask('task-14', 'project-d', [], false),
            ];

            const count = groupTaskCount('group-2', projects, tasks);
            // project-c: 2 incomplete + project-d: 2 incomplete = 4
            expect(count).toBe(4);
        });

        it('should not count subtasks in group', () => {
            const tasks: TodoItem[] = [
                ...sampleTasks,
                {
                    ...createTask('task-sub', 'project-c', [], false),
                    parentId: 'task-7'
                },
            ];

            const count = groupTaskCount('group-2', sampleProjects, tasks);
            expect(count).toBe(2); // Subtask not counted
        });
    });

    describe('Inbox and Today Counts', () => {
        function inboxCount(tasks: TodoItem[]): number {
            return tasks.filter(t => 
                (!t.projectId || t.projectId === 'inbox') && 
                !t.isChecked && 
                !t.parentId
            ).length;
        }

        function todayCount(tasks: TodoItem[]): number {
            const todayEnd = new Date();
            todayEnd.setHours(23, 59, 59, 999);
            
            return tasks.filter(t => {
                if (!t.dueDate || t.isChecked || t.parentId) return false;
                return new Date(t.dueDate) <= todayEnd;
            }).length;
        }

        it('should count inbox tasks correctly', () => {
            const count = inboxCount(sampleTasks);
            // task-10 (undefined projectId) and task-11 (inbox projectId)
            expect(count).toBe(2);
        });

        it('should not count completed inbox tasks', () => {
            const tasks: TodoItem[] = [
                ...sampleTasks,
                createTask('task-inbox-completed', 'inbox', [], true),
            ];
            
            const count = inboxCount(tasks);
            expect(count).toBe(2); // Completed task not counted
        });

        it('should not count subtasks in inbox', () => {
            const tasks: TodoItem[] = [
                ...sampleTasks,
                { 
                    ...createTask('task-inbox-sub', 'inbox', [], false), 
                    parentId: 'task-10' 
                },
            ];
            
            const count = inboxCount(tasks);
            expect(count).toBe(2); // Subtask not counted
        });

        it('should count today tasks', () => {
            const today = new Date();
            const tasks: TodoItem[] = [
                { 
                    ...createTask('task-today-1'), 
                    dueDate: new Date(today.setHours(10, 0, 0, 0)) 
                },
                { 
                    ...createTask('task-today-2'), 
                    dueDate: new Date(today.setHours(23, 59, 59, 999)) 
                },
            ];
            
            const count = todayCount(tasks);
            expect(count).toBe(2);
        });

        it('should not count tomorrow tasks as today', () => {
            const today = new Date();
            const tomorrow = new Date(today);
            tomorrow.setDate(tomorrow.getDate() + 1);
            
            const tasks: TodoItem[] = [
                { 
                    ...createTask('task-tomorrow'), 
                    dueDate: tomorrow 
                },
            ];
            
            const count = todayCount(tasks);
            expect(count).toBe(0);
        });

        it('should not count completed today tasks', () => {
            const today = new Date();
            const tasks: TodoItem[] = [
                { 
                    ...createTask('task-today-completed'), 
                    dueDate: today,
                    isChecked: true 
                },
            ];
            
            const count = todayCount(tasks);
            expect(count).toBe(0);
        });
    });

    describe('Edge Cases', () => {
        it('should handle empty tasks array', () => {
            const emptyTasks: TodoItem[] = [];
            
            const tagCounts = new Map<string, number>();
            emptyTasks.forEach(t => {
                if (t.tags) {
                    [...new Set(t.tags)].forEach(tag => {
                        tagCounts.set(tag, (tagCounts.get(tag) || 0) + 1);
                    });
                }
            });
            
            expect(tagCounts.size).toBe(0);
        });

        it('should handle very large tag counts', () => {
            const tasks: TodoItem[] = Array.from({ length: 1000 }, (_, i) => 
                createTask(`task-${i}`, 'project-a', ['common-tag'], false)
            );
            
            const allTags = new Map<string, number>();
            tasks.forEach(t => {
                if (t.tags) {
                    [...new Set(t.tags)].forEach(tag => {
                        allTags.set(tag, (allTags.get(tag) || 0) + 1);
                    });
                }
            });
            
            expect(allTags.get('common-tag')).toBe(1000);
        });

        it('should handle project with all completed tasks', () => {
            const tasks: TodoItem[] = [
                createTask('task-1', 'project-x', [], true),
                createTask('task-2', 'project-x', [], true),
                createTask('task-3', 'project-x', [], true),
            ];
            
            const count = tasks.filter(t => 
                t.projectId === 'project-x' && 
                !t.parentId && 
                !t.isChecked
            ).length;
            
            expect(count).toBe(0);
        });

        it('should handle group with all projects having zero tasks', () => {
            const projects: Project[] = [
                { id: 'project-empty-1', name: 'Empty 1', color: '#000000', viewStyle: 'list', isFavorite: false, parentId: 'group-x', updatedAt: new Date() },
                { id: 'project-empty-2', name: 'Empty 2', color: '#000000', viewStyle: 'list', isFavorite: false, parentId: 'group-x', updatedAt: new Date() },
            ];
            
            const tasks: TodoItem[] = [
                createTask('task-other', 'other-project', [], false),
            ];
            
            const groupProjectIds = projects.filter(p => p.parentId === 'group-x').map(p => p.id);
            const count = tasks.filter(t => 
                t.projectId && 
                groupProjectIds.includes(t.projectId) && 
                !t.parentId && 
                !t.isChecked
            ).length;
            
            expect(count).toBe(0);
        });
    });
});
