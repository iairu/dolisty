/**
 * Tests for TaskItem - Sparkles effect on task completion
 */

import { describe, it, expect, beforeEach, afterEach, vi } from 'vitest';
import { render, cleanup, fireEvent } from '@testing-library/svelte';
import TaskItem from './TaskItem.svelte';
import type { TodoItem } from '../../lib/types';
import { sparklesService } from '../../lib/SparklesService';

// Mock the sparkles service
vi.mock('../../lib/SparklesService', () => ({
    sparklesService: {
        show: vi.fn(),
    },
}));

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

describe('TaskItem - Sparkles Effect', () => {
    const mockTask: TodoItem = {
        id: 'test-1',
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

    beforeEach(() => {
        document.documentElement.removeAttribute('data-theme');
        document.documentElement.removeAttribute('data-no-animations');
        localStorage.clear();
        localStorage.setItem('sparklesEnabled', 'true'); // Default to enabled
        vi.clearAllMocks();
    });

    afterEach(() => {
        cleanup();
    });

    it('should call sparklesService.show when task is checked off (sparkles enabled)', async () => {
        const { container } = render(TaskItem, {
            props: {
                task: { ...mockTask, isChecked: false },
                projectName: 'Test Project'
            },
        });

        await new Promise(resolve => setTimeout(resolve, 50));

        // Click the checkbox to trigger sparkles
        const checkbox = container.querySelector('.checkbox') as HTMLElement;
        expect(checkbox).toBeInTheDocument();
        await fireEvent.click(checkbox);

        await new Promise(resolve => setTimeout(resolve, 100));

        // Check that sparklesService.show was called
        expect(sparklesService.show).toHaveBeenCalledTimes(1);
        expect(sparklesService.show).toHaveBeenCalledWith(expect.objectContaining({
            duration: 1000
        }));
    });

    it('should NOT call sparklesService.show when sparkles disabled', async () => {
        // Disable sparkles in localStorage
        localStorage.setItem('sparklesEnabled', 'false');

        const { container } = render(TaskItem, {
            props: {
                task: { ...mockTask, isChecked: false },
                projectName: 'Test Project'
            },
        });

        await new Promise(resolve => setTimeout(resolve, 50));

        // Click the checkbox
        const checkbox = container.querySelector('.checkbox') as HTMLElement;
        await fireEvent.click(checkbox);

        await new Promise(resolve => setTimeout(resolve, 100));

        // Check that sparklesService.show was NOT called
        expect(sparklesService.show).not.toHaveBeenCalled();
    });

    it('should NOT call sparklesService.show when task is unchecked', async () => {
        const { container } = render(TaskItem, {
            props: {
                task: { ...mockTask, isChecked: true }, // Start checked
                projectName: 'Test Project'
            },
        });

        await new Promise(resolve => setTimeout(resolve, 50));

        // Click the checkbox to uncheck
        const checkbox = container.querySelector('.checkbox') as HTMLElement;
        await fireEvent.click(checkbox);

        await new Promise(resolve => setTimeout(resolve, 100));

        // Check that sparklesService.show was NOT called (only shows on check, not uncheck)
        expect(sparklesService.show).not.toHaveBeenCalled();
    });

    it('should read sparklesEnabled from localStorage on mount', async () => {
        // Set to disabled
        localStorage.setItem('sparklesEnabled', 'false');

        const mockTask: TodoItem = {
            id: 'test-2',
            title: 'Test Task 2',
            isChecked: false,
            priority: 1,
            isRecurring: false,
            kanbanOrder: 0,
            createdDate: new Date(),
            attachments: [],
            updatedAt: new Date(),
            hlc_timestamp: 'test'
        };

        const { container } = render(TaskItem, {
            props: {
                task: mockTask,
                projectName: 'Test Project'
            },
        });

        await new Promise(resolve => setTimeout(resolve, 50));

        // Click the checkbox
        const checkbox = container.querySelector('.checkbox') as HTMLElement;
        await fireEvent.click(checkbox);

        await new Promise(resolve => setTimeout(resolve, 100));

        // Should NOT call sparklesService.show because disabled in localStorage
        expect(sparklesService.show).not.toHaveBeenCalled();
    });

    it('should default to sparkles enabled when localStorage not set', async () => {
        // Don't set sparklesEnabled in localStorage - should default to true
        localStorage.removeItem('sparklesEnabled');

        const mockTask: TodoItem = {
            id: 'test-3',
            title: 'Test Task 3',
            isChecked: false,
            priority: 1,
            isRecurring: false,
            kanbanOrder: 0,
            createdDate: new Date(),
            attachments: [],
            updatedAt: new Date(),
            hlc_timestamp: 'test'
        };

        const { container } = render(TaskItem, {
            props: {
                task: mockTask,
                projectName: 'Test Project'
            },
        });

        await new Promise(resolve => setTimeout(resolve, 50));

        // Click the checkbox
        const checkbox = container.querySelector('.checkbox') as HTMLElement;
        await fireEvent.click(checkbox);

        await new Promise(resolve => setTimeout(resolve, 100));

        // Should call sparklesService.show because default is enabled
        expect(sparklesService.show).toHaveBeenCalledTimes(1);
    });
});
