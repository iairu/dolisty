import { render, fireEvent, screen, within } from '@testing-library/svelte';
import { describe, it, expect, vi } from 'vitest';
import ContextMenu from './ContextMenu.svelte';
import type { TodoItem } from '../../lib/types';

describe('ContextMenu', () => {
    const mockTask: TodoItem = {
        id: '1',
        title: 'Test Task',
        isChecked: false,
        priority: 1,
        isRecurring: false,
        projectId: 'inbox',
        createdDate: new Date(),
        updatedAt: new Date(),
        dueDate: undefined,
        kanbanOrder: 0,
        attachments: []
    };

    it('dispatches setCustomDate when a date is selected in DatePicker', async () => {
        const mockAction = vi.fn();
        const { container } = render(ContextMenu, {
            props: {
                x: 0,
                y: 0,
                task: mockTask,
                projects: [],
                onaction: (detail: any) => mockAction(detail)
            }
        });

        const contextMenu = within(container);

        // 1. Open DatePicker
        const pickDateBtn = contextMenu.getByText('Pick Date');
        await fireEvent.click(pickDateBtn);

        // 2. Select a date (today's shortcut for simplicity)
        // Find the "Today" button specifically in THIS container
        const todayButtons = contextMenu.getAllByText('Today');
        const datePickerTodayBtn = todayButtons.find((b: any) => b.classList.contains('shortcut-btn'));

        if (datePickerTodayBtn) {
            await fireEvent.click(datePickerTodayBtn);
        } else {
            throw new Error('Could not find DatePicker Today button in current container');
        }

        // 3. Verify action was dispatched
        expect(mockAction).toHaveBeenCalled();
        const call = mockAction.mock.calls[0][0];
        expect(call.action).toBe('setCustomDate');
        expect(call.value).toBe(new Date().toISOString().split('T')[0]);
    });

    it('dispatches setDueDate actions correctly', async () => {
        const mockAction = vi.fn();
        const { container } = render(ContextMenu, {
            props: {
                x: 0,
                y: 0,
                task: mockTask,
                projects: [],
                onaction: (detail: any) => mockAction(detail)
            }
        });

        const contextMenu = within(container);

        // Find specifically by text and class and ensure it's in our container
        const todayButtons = contextMenu.getAllByText('Today');
        const mainTodayBtn = todayButtons.find((b: any) => b.classList.contains('menu-item'));

        if (mainTodayBtn) {
            await fireEvent.click(mainTodayBtn);
        } else {
            throw new Error('Could not find main Today button in current container');
        }

        expect(mockAction).toHaveBeenCalledWith(expect.objectContaining({
            action: 'setDueDate',
            value: 'today'
        }));
    });
});
