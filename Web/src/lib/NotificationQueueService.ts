import { invoke } from '@tauri-apps/api/core';
import type { TodoItem, Project } from './types';
import { RecurrenceService } from './RecurrenceService';

type QueuedTask = {
    taskId: string;
    nextOccurrenceTime: number;
    timeoutId: number;
};

export class NotificationQueueService {
    private isDesktop: boolean = false;
    private queue: Map<string, QueuedTask> = new Map();
    // Observable set of currently tracked task IDs
    private queuedTaskIds: Set<string> = new Set();
    // Subscribers for queue changes
    private subscribers: Set<(queuedIds: Set<string>) => void> = new Set();

    constructor() {
        this.checkDesktop();
    }

    private checkDesktop() {
        if (typeof window !== 'undefined') {
            this.isDesktop = !!((window as any).__TAURI__ || (window as any).__TAURI_INTERNALS__);
        }
    }

    async init(): Promise<boolean> {
        console.log('[NotificationQueueService] init called, isDesktop:', this.isDesktop);
        return this.isDesktop;
    }

    public async setMode(mode: string) {
        if (mode === 'disabled') {
            // Clear all pending timeouts
            this.queue.forEach((job) => clearTimeout(job.timeoutId));
            this.queue.clear();
            this.queuedTaskIds.clear();
            this.emitChange();
        } else {
            // If we are enabling it, we should ideally trigger a sync.
            // Since we don't have easy access to 'tasks' here without passing them,
            // we'll just wait for the next natural sync or let the caller trigger it.
        }

        // Emit event for open notification windows
        try {
            const { emit } = await import('@tauri-apps/api/event');
            await emit('notification://mode-change', { mode });
        } catch (e) {
            // Likely not in tauri environment
        }
    }

    public subscribe(callback: (queuedIds: Set<string>) => void): () => void {
        this.subscribers.add(callback);
        callback(new Set(this.queuedTaskIds)); // Initial emit
        return () => this.subscribers.delete(callback);
    }

    private emitChange() {
        const copy = new Set(this.queuedTaskIds);
        this.subscribers.forEach(cb => cb(copy));
    }

    // Call this whenever tasks change
    public syncTasks(tasks: TodoItem[], projects: Project[]) {
        if (!this.isDesktop) return;

        // Clear existing queue to rebuild
        this.queue.forEach((job) => clearTimeout(job.timeoutId));
        this.queue.clear();
        this.queuedTaskIds.clear();

        const now = Date.now();

        // Include generated recurring occurrences
        const tasksToCheck = this.getTasksWithRecurringOccurrences(tasks);

        for (const task of tasksToCheck) {
            if (!task.dueDate || task.isChecked || task.parentId) continue;

            const dueDate = new Date(task.dueDate).getTime();

            // If task is due in the future
            if (dueDate > now) {
                const msUntilDue = dueDate - now;

                // Browsers limit setTimeout to ~24.8 days (2147483647 ms)
                // We'll only queue tasks due within the next 24 days.
                if (msUntilDue > 2147483647) continue;

                // Schedule notification
                const timeoutId = window.setTimeout(() => {
                    this.executeNotification(task, projects);
                }, msUntilDue);

                // Use the original task ID for tracking (remove "-next" for recurring)
                const trackingId = task.originalTaskId || task.id;

                this.queue.set(task.id, {
                    taskId: task.id,
                    nextOccurrenceTime: dueDate,
                    timeoutId
                });
                this.queuedTaskIds.add(trackingId);
            }
        }

        this.emitChange();
    }

    private async executeNotification(task: TodoItem, projects: Project[]) {
        if (!this.isDesktop) return;

        // Remove from queue
        this.queue.delete(task.id);
        const trackingId = task.originalTaskId || task.id;

        // Only remove tracking ID if there are no other occurrences of this task in queue
        if (!Array.from(this.queue.values()).some(q => q.taskId.startsWith(trackingId))) {
            this.queuedTaskIds.delete(trackingId);
        }
        this.emitChange();

        // 1. Get Project Name
        const projectName = projects.find(p => p.id === task.projectId)?.name || 'Inbox';

        // 2. Format Date and Time
        const dueDateObj = new Date(task.dueDate!);
        const dateStr = dueDateObj.toLocaleDateString(undefined, { weekday: 'short', month: 'short', day: 'numeric' });
        const timeStr = dueDateObj.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });

        // 3. Construct JSON Payload
        const payloadData = {
            taskId: trackingId,
            projectName,
            priority: task.priority,
            dateStr,
            timeStr
        };

        const jsonBody = JSON.stringify(payloadData);

        // Send via Tauri back-end
        const notificationMode = localStorage.getItem('notificationMode') || 'timeout';
        if (notificationMode === 'disabled') return;

        try {
            await invoke('send_notification', {
                payload: {
                    title: task.title,
                    body: jsonBody,
                    mode: notificationMode
                }
            });
        } catch (e) {
            console.warn('[NotificationQueueService] Failed to send notification:', e);
        }
    }

    private getTasksWithRecurringOccurrences(tasks: TodoItem[]): TodoItem[] {
        const result: TodoItem[] = [...tasks];
        const now = new Date();

        for (const task of tasks) {
            if (!task.isRecurring || !task.recurrenceRule || task.isChecked) continue;

            const nextOccurrence = RecurrenceService.createNextOccurrence(task, now);
            if (nextOccurrence && nextOccurrence.dueDate) {
                const occurrenceWithMeta: TodoItem = {
                    ...nextOccurrence,
                    id: `${task.id}-next`,
                    title: task.title,
                    dueDate: nextOccurrence.dueDate,
                    isRecurring: false,
                    originalTaskId: task.id
                };
                result.push(occurrenceWithMeta);
            }
        }

        return result;
    }
}

export const notificationQueueService = new NotificationQueueService();
