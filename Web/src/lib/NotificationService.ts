import { invoke } from '@tauri-apps/api/core';
import type { TodoItem } from './types';
import { RecurrenceService } from './RecurrenceService';

class NotificationService {
  private checkInterval: number | null = null;
  private notifiedTaskIds: Set<string> = new Set();
  private isDesktop: boolean = false;

  constructor() {
    this.checkDesktop();
  }

  private checkDesktop() {
    if (typeof window !== 'undefined') {
      this.isDesktop = !!(window as any).__TAURI__;
    }
  }

  async init(): Promise<boolean> {
    console.log('[NotificationService] init called, isDesktop:', this.isDesktop);

    if (!this.isDesktop) {
      console.log('[NotificationService] Not running in Tauri, skipping notification init');
      return false;
    }

    try {
      console.log('[NotificationService] Desktop notifications enabled via custom UI');
      this.startPeriodicCheck();
      return true;
    } catch (e) {
      console.warn('[NotificationService] Failed to initialize notifications:', e);
      return false;
    }
  }

  private startPeriodicCheck() {
    if (this.checkInterval) {
      return;
    }

    // Check every minute for due tasks
    this.checkInterval = window.setInterval(() => {
      this.checkDueTasks();
    }, 60000);

    // Also check immediately
    setTimeout(() => this.checkDueTasks(), 5000);
  }

  stopPeriodicCheck() {
    if (this.checkInterval) {
      clearInterval(this.checkInterval);
      this.checkInterval = null;
    }
  }

  async checkDueTasks(tasks: TodoItem[] = []) {
    if (!this.isDesktop || tasks.length === 0) {
      return;
    }

    const now = new Date();
    const currentHour = now.getHours();
    const currentMinute = now.getMinutes();

    // Get all tasks to check (including recurring ones and their generated occurrences)
    const tasksToCheck = this.getTasksWithRecurringOccurrences(tasks);

    for (const task of tasksToCheck) {
      if (!task.dueDate || task.isChecked || task.parentId) {
        continue;
      }

      const dueDate = new Date(task.dueDate);
      
      // Only notify for tasks due today or overdue
      const isToday = dueDate.toDateString() === now.toDateString();
      const isOverdue = dueDate < now && dueDate.toDateString() !== now.toDateString();
      
      if (!isToday && !isOverdue) {
        continue;
      }

      // Check if due time is within the next few minutes or is already past
      const dueHour = dueDate.getHours();
      const dueMinute = dueDate.getMinutes();
      
      // Calculate minutes until due
      const minutesUntilDue = (dueHour * 60 + dueMinute) - (currentHour * 60 + currentMinute);
      
      // Notify if due within the next minute (just became due) or was due in the last 10 minutes
      const notificationKey = `${task.id}-${dueDate.toISOString()}`;
      
      if (isOverdue || (minutesUntilDue <= 0 && minutesUntilDue > -10)) {
        // Task just became due or is overdue
        if (!this.notifiedTaskIds.has(notificationKey)) {
          await this.sendTaskNotification(task, isOverdue ? 'Task is overdue!' : 'Task is due now!');
          this.notifiedTaskIds.add(notificationKey);
        }
      } else if (minutesUntilDue > 0 && minutesUntilDue <= 5) {
        // Task is due in the next 5 minutes
        if (!this.notifiedTaskIds.has(notificationKey)) {
          await this.sendTaskNotification(task, `Task due in ${minutesUntilDue} minute${minutesUntilDue === 1 ? '' : 's'}`);
          this.notifiedTaskIds.add(notificationKey);
        }
      }
    }
  }

  private getTasksWithRecurringOccurrences(tasks: TodoItem[]): TodoItem[] {
    const result: TodoItem[] = [...tasks];
    const now = new Date();
    
    // For recurring tasks, generate the next occurrence and add it to the list
    for (const task of tasks) {
      if (!task.isRecurring || !task.recurrenceRule || task.isChecked) {
        continue;
      }

      // Get the next occurrence of the recurring task
      const nextOccurrence = RecurrenceService.createNextOccurrence(task, now);
      if (nextOccurrence && nextOccurrence.dueDate) {
        // Mark it as a generated occurrence for tracking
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

  private async sendTaskNotification(task: TodoItem, body: string) {
    console.log('[NotificationService] sendTaskNotification called, isDesktop:', this.isDesktop);

    if (!this.isDesktop) {
      console.log('[NotificationService] Not desktop, skipping');
      return;
    }

    // Check notification mode setting
    const notificationMode = localStorage.getItem('notificationMode') || 'timeout';
    if (notificationMode === 'disabled') {
      console.log('[NotificationService] Notifications disabled, skipping');
      return;
    }

    try {
      console.log('[NotificationService] Sending notification:', task.title, body);
      await this.sendNotificationViaBackend(task.title, body);
      console.log(`[NotificationService] Sent notification for task: ${task.title}`);
    } catch (e) {
      console.warn('[NotificationService] Failed to send notification:', e);
    }
  }

  private async sendNotificationViaBackend(title: string, body: string) {
    // Get current notification mode
    const notificationMode = localStorage.getItem('notificationMode') || 'timeout';
    
    try {
      const result = await invoke('send_notification', {
        payload: { title, body, mode: notificationMode }
      });
    } catch (error) {
      console.error('[NotificationService] Invoke error:', error);
      throw error;
    }
  }

  // Clear notification state (call when tasks are updated)
  clearNotificationState() {
    this.notifiedTaskIds.clear();
  }

  // Remove a specific task from notification tracking
  removeTaskFromTracking(taskId: string) {
    for (const key of this.notifiedTaskIds) {
      if (key.startsWith(taskId + '-') || key.includes(taskId)) {
        this.notifiedTaskIds.delete(key);
      }
    }
  }
}

export const notificationService = new NotificationService();
