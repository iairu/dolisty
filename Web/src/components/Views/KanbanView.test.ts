import { describe, it, expect, beforeEach, afterEach, vi } from 'vitest';
import { render, cleanup, fireEvent } from '@testing-library/svelte';
import KanbanView from './KanbanView.svelte';
import type { TodoItem, Section } from '../../lib/types';

// Mock the adapter
vi.mock('../../services/Adapter', () => ({
    activeAdapter: {
        getTasks: vi.fn().mockResolvedValue([]),
        getProjects: vi.fn().mockResolvedValue([]),
        getProjectGroups: vi.fn().mockResolvedValue([]),
        getSections: vi.fn().mockResolvedValue([]),
        saveTask: vi.fn().mockResolvedValue(undefined),
        saveProject: vi.fn().mockResolvedValue(undefined),
        saveProjectGroup: vi.fn().mockResolvedValue(undefined),
        saveSection: vi.fn().mockResolvedValue(undefined),
        deleteTask: vi.fn().mockResolvedValue(undefined),
        deleteProject: vi.fn().mockResolvedValue(undefined),
        deleteProjectGroup: vi.fn().mockResolvedValue(undefined),
        deleteSection: vi.fn().mockResolvedValue(undefined),
        getCloudValue: vi.fn().mockResolvedValue(null),
        setCloudValue: vi.fn().mockResolvedValue(undefined),
        logAction: vi.fn().mockResolvedValue(undefined),
        getActionLogs: vi.fn().mockResolvedValue([]),
    },
}));

describe('KanbanView - Section Delete Button', () => {
    beforeEach(() => {
        vi.clearAllMocks();
        document.documentElement.removeAttribute('data-theme');
        localStorage.clear();
    });

    afterEach(() => {
        cleanup();
    });

    it('should render delete button for each explicit section', async () => {
        const sections: Section[] = [
            { id: 'section-1', name: 'To Do', sortOrder: 0, updatedAt: new Date(), hlc_timestamp: 'test' },
            { id: 'section-2', name: 'In Progress', sortOrder: 1, updatedAt: new Date(), hlc_timestamp: 'test' },
            { id: 'section-3', name: 'Done', sortOrder: 2, updatedAt: new Date(), hlc_timestamp: 'test' },
        ];

        const tasks: TodoItem[] = [];

        const { container } = render(KanbanView, {
            props: {
                tasks,
                sections,
            },
        });

        await new Promise(resolve => setTimeout(resolve, 10));

        // Should have 3 delete buttons (one for each explicit section)
        const deleteButtons = container.querySelectorAll('.delete-column-btn');
        expect(deleteButtons).toHaveLength(3);
    });

    it('should NOT show delete button for "No Section" column', async () => {
        const sections: Section[] = [
            { id: 'section-1', name: 'To Do', sortOrder: 0, updatedAt: new Date(), hlc_timestamp: 'test' },
        ];

        // Add an unsectioned task to force "No Section" column to appear
        const tasks: TodoItem[] = [
            { 
                id: 'task-no-section', 
                title: 'No Section Task', 
                isChecked: false, 
                priority: 1, 
                isRecurring: false, 
                kanbanOrder: 0, 
                createdDate: new Date(), 
                attachments: [], 
                updatedAt: new Date(), 
                hlc_timestamp: 'test' 
            },
        ];

        const { container } = render(KanbanView, {
            props: {
                tasks,
                sections,
            },
        });

        await new Promise(resolve => setTimeout(resolve, 10));

        // Find all columns
        const columns = container.querySelectorAll('.column');
        
        // "No Section" column should exist
        const noSectionColumn = Array.from(columns).find(col => 
            col.querySelector('.column-title')?.textContent?.trim() === 'No Section'
        );
        
        expect(noSectionColumn).toBeDefined();
        
        // "No Section" column should NOT have delete button
        if (noSectionColumn) {
            const deleteButton = noSectionColumn.querySelector('.delete-column-btn');
            expect(deleteButton).toBeNull();
        }
        
        // "To Do" column SHOULD have delete button
        const todoColumn = Array.from(columns).find(col => 
            col.querySelector('.column-title')?.textContent?.trim() === 'To Do'
        );
        
        expect(todoColumn?.querySelector('.delete-column-btn')).toBeInTheDocument();
    });

    it('should not show delete button when there are no sections', async () => {
        const sections: Section[] = [];
        const tasks: TodoItem[] = [];

        const { container } = render(KanbanView, {
            props: {
                tasks,
                sections,
            },
        });

        await new Promise(resolve => setTimeout(resolve, 10));

        const deleteButtons = container.querySelectorAll('.delete-column-btn');
        expect(deleteButtons).toHaveLength(0);
    });

    it('should have correct delete button attributes', async () => {
        const sections: Section[] = [
            { id: 'section-1', name: 'To Do', sortOrder: 0, updatedAt: new Date(), hlc_timestamp: 'test' },
        ];

        const tasks: TodoItem[] = [];

        const { container } = render(KanbanView, {
            props: {
                tasks,
                sections,
            },
        });

        await new Promise(resolve => setTimeout(resolve, 10));

        const deleteButton = container.querySelector('.delete-column-btn');
        expect(deleteButton).toBeInTheDocument();
        expect(deleteButton?.getAttribute('title')).toBe('Remove Section');
    });

    it('should show delete button on hover via CSS class', async () => {
        const sections: Section[] = [
            { id: 'section-1', name: 'To Do', sortOrder: 0, updatedAt: new Date(), hlc_timestamp: 'test' },
        ];

        const tasks: TodoItem[] = [];

        const { container } = render(KanbanView, {
            props: {
                tasks,
                sections,
            },
        });

        await new Promise(resolve => setTimeout(resolve, 10));

        const column = container.querySelector('.column');
        const deleteButton = column?.querySelector('.delete-column-btn');
        
        expect(deleteButton).toBeInTheDocument();
        // The button should have the svelte class for styling
        expect(deleteButton?.classList.contains('delete-column-btn')).toBe(true);
    });

    it('should render sections in correct order based on sortOrder', async () => {
        const sections: Section[] = [
            { id: 'section-3', name: 'Done', sortOrder: 2, updatedAt: new Date(), hlc_timestamp: 'test' },
            { id: 'section-1', name: 'To Do', sortOrder: 0, updatedAt: new Date(), hlc_timestamp: 'test' },
            { id: 'section-2', name: 'In Progress', sortOrder: 1, updatedAt: new Date(), hlc_timestamp: 'test' },
        ];

        const tasks: TodoItem[] = [];

        const { container } = render(KanbanView, {
            props: {
                tasks,
                sections,
            },
        });

        await new Promise(resolve => setTimeout(resolve, 10));

        const columnTitles = container.querySelectorAll('.column-title');
        const titles = Array.from(columnTitles).map(el => el.textContent?.trim());
        
        // Sections should be sorted by sortOrder
        expect(titles).toEqual(['To Do', 'In Progress', 'Done']);
        
        // Each should have a delete button
        const deleteButtons = container.querySelectorAll('.delete-column-btn');
        expect(deleteButtons).toHaveLength(3);
    });

    it('should handle section with tasks assigned', async () => {
        const sections: Section[] = [
            { id: 'section-1', name: 'Active', sortOrder: 0, updatedAt: new Date(), hlc_timestamp: 'test' },
        ];

        const tasks: TodoItem[] = [
            { 
                id: 'task-1', 
                title: 'Task 1', 
                isChecked: false, 
                priority: 1, 
                isRecurring: false, 
                kanbanOrder: 0, 
                createdDate: new Date(), 
                sectionId: 'section-1',
                attachments: [], 
                updatedAt: new Date(), 
                hlc_timestamp: 'test' 
            },
        ];

        const { container } = render(KanbanView, {
            props: {
                tasks,
                sections,
            },
        });

        await new Promise(resolve => setTimeout(resolve, 10));

        // Verify the section column exists and has delete button
        const columns = container.querySelectorAll('.column');
        const activeColumn = Array.from(columns).find(col => 
            col.querySelector('.column-title')?.textContent?.trim() === 'Active'
        );
        
        expect(activeColumn).toBeDefined();
        expect(activeColumn?.querySelector('.delete-column-btn')).toBeInTheDocument();
        
        // Verify task count is shown
        const countElement = activeColumn?.querySelector('.count');
        expect(countElement?.textContent?.trim()).toBe('1');
    });
});
