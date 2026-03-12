import { describe, it, expect, beforeEach, vi } from 'vitest';
import { NotificationQueueService } from '../NotificationQueueService';
import type { TodoItem } from '../types';

vi.mock('@tauri-apps/api/core', () => ({
    invoke: vi.fn(),
}));

vi.mock('@tauri-apps/api/event', () => ({
    emit: vi.fn(),
}));

vi.mock('@tauri-apps/api/window', () => ({
    getCurrentWindow: vi.fn().mockReturnValue({
        label: 'main'
    })
}));

describe('NotificationQueueService', () => {
    let service: NotificationQueueService;

    beforeEach(() => {
        vi.useFakeTimers();
        service = new NotificationQueueService();
        // @ts-ignore - force isDesktop to true for testing logic
        service.isDesktop = true;
    });

    it('should initialize and return desktop status', async () => {
        const isDesktop = await service.init();
        expect(isDesktop).toBe(true);
    });

    it('should set mode and clear queue when disabled', async () => {
        const spyEmit = vi.fn();
        service.subscribe(spyEmit);

        await service.setMode('disabled');

        // @ts-ignore - access private
        expect(service.queue.size).toBe(0);
        // @ts-ignore - access private
        expect(service.queuedTaskIds.size).toBe(0);
        expect(spyEmit).toHaveBeenCalled();
    });

    it('should sync tasks and queue future ones', () => {
        const tasks: TodoItem[] = [
            {
                id: 'test-task',
                title: 'Test Task',
                isChecked: false,
                priority: 4,
                isRecurring: false,
                dueDate: new Date(Date.now() + 10000), // 10s from now
                attachments: [],
                updatedAt: new Date(),
                createdDate: new Date(),
                kanbanOrder: 0
            }
        ];

        service.syncTasks(tasks, []);

        // @ts-ignore - access private
        expect(service.queuedTaskIds.has('test-task')).toBe(true);
    });

    it('should not queue completed tasks during sync', () => {
        const tasks: TodoItem[] = [
            {
                id: 'completed-task',
                title: 'Completed',
                isChecked: true,
                priority: 4,
                isRecurring: false,
                dueDate: new Date(Date.now() + 10000),
                attachments: [],
                updatedAt: new Date(),
                createdDate: new Date(),
                kanbanOrder: 0
            }
        ];

        service.syncTasks(tasks, []);

        // @ts-ignore - access private
        expect(service.queuedTaskIds.has('completed-task')).toBe(false);
    });

    it('should filter past tasks during sync', () => {
        const tasks: TodoItem[] = [
            {
                id: 'future',
                title: 'Future Task',
                isChecked: false,
                priority: 4,
                isRecurring: false,
                dueDate: new Date(Date.now() + 5000),
                attachments: [],
                updatedAt: new Date(),
                createdDate: new Date(),
                kanbanOrder: 0
            },
            {
                id: 'past',
                title: 'Past Task',
                isChecked: false,
                priority: 4,
                isRecurring: false,
                dueDate: new Date(Date.now() - 5000),
                attachments: [],
                updatedAt: new Date(),
                createdDate: new Date(),
                kanbanOrder: 1
            }
        ];

        service.syncTasks(tasks, []);

        // @ts-ignore - access private
        expect(service.queuedTaskIds.has('future')).toBe(true);
        // @ts-ignore - access private
        expect(service.queuedTaskIds.has('past')).toBe(false);
    });
});
