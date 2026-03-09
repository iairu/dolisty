import { describe, it, expect } from 'vitest';
import { RecurrenceService } from '../RecurrenceService';
import type { TodoItem, RecurrenceRule } from '../types';

describe('RecurrenceService', () => {
    describe('getNextDueDate', () => {
        it('should calculate next day for daily recurrence', () => {
            const rule: RecurrenceRule = { frequency: 'daily', interval: 1 };
            const baseDate = new Date('2024-01-15T10:00:00Z');
            const nextDate = RecurrenceService.getNextDueDate(rule, baseDate);
            
            expect(nextDate).toBeDefined();
            expect(nextDate!.getDate()).toBe(16);
            expect(nextDate!.getMonth()).toBe(0); // January
            expect(nextDate!.getFullYear()).toBe(2024);
        });

        it('should calculate next week for weekly recurrence', () => {
            const rule: RecurrenceRule = { frequency: 'weekly', interval: 1 };
            const baseDate = new Date('2024-01-15T10:00:00Z');
            const nextDate = RecurrenceService.getNextDueDate(rule, baseDate);
            
            expect(nextDate!.getDate()).toBe(22);
        });

        it('should calculate next month for monthly recurrence', () => {
            const rule: RecurrenceRule = { frequency: 'monthly', interval: 1 };
            const baseDate = new Date('2024-01-15T10:00:00Z');
            const nextDate = RecurrenceService.getNextDueDate(rule, baseDate);
            
            expect(nextDate!.getMonth()).toBe(1); // February
            expect(nextDate!.getFullYear()).toBe(2024);
        });

        it('should handle month end edge case', () => {
            const rule: RecurrenceRule = { frequency: 'monthly', interval: 1 };
            const baseDate = new Date('2024-01-31T10:00:00Z');
            const nextDate = RecurrenceService.getNextDueDate(rule, baseDate);
            
            // Jan 31 -> Feb 29 (2024 is leap year)
            expect(nextDate!.getMonth()).toBe(1);
            expect(nextDate!.getDate()).toBe(29);
        });

        it('should calculate next year for yearly recurrence', () => {
            const rule: RecurrenceRule = { frequency: 'yearly', interval: 1 };
            const baseDate = new Date('2024-01-15T10:00:00Z');
            const nextDate = RecurrenceService.getNextDueDate(rule, baseDate);
            
            expect(nextDate!.getFullYear()).toBe(2025);
        });

        it('should skip weekends for weekdays recurrence', () => {
            const rule: RecurrenceRule = { frequency: 'weekdays' };
            // Friday
            const baseDate = new Date('2024-01-12T10:00:00Z');
            const nextDate = RecurrenceService.getNextDueDate(rule, baseDate);
            
            // Should skip to Monday
            expect(nextDate!.getDay()).toBe(1); // Monday
            expect(nextDate!.getDate()).toBe(15);
        });

        it('should handle custom interval in days', () => {
            const rule: RecurrenceRule = { frequency: 'custom', interval: 3, customUnit: 'days' };
            const baseDate = new Date('2024-01-15T10:00:00Z');
            const nextDate = RecurrenceService.getNextDueDate(rule, baseDate);
            
            expect(nextDate!.getDate()).toBe(18);
        });

        it('should return null if past end date', () => {
            const rule: RecurrenceRule = { 
                frequency: 'daily', 
                interval: 1, 
                endDate: new Date('2024-01-20T10:00:00Z') 
            };
            const baseDate = new Date('2024-01-20T10:00:00Z');
            const nextDate = RecurrenceService.getNextDueDate(rule, baseDate);
            
            expect(nextDate).toBeNull();
        });
    });

    describe('getNextWeekdayOccurrence', () => {
        it('should find next Monday from Friday', () => {
            const rule: RecurrenceRule = { frequency: 'weekly', daysOfWeek: [1] }; // Monday
            const baseDate = new Date('2024-01-12T10:00:00Z'); // Friday
            const nextDate = RecurrenceService.getNextWeekdayOccurrence(rule, baseDate);
            
            expect(nextDate!.getDay()).toBe(1);
            expect(nextDate!.getDate()).toBe(15);
        });

        it('should find next occurrence with multiple days', () => {
            const rule: RecurrenceRule = { frequency: 'weekly', daysOfWeek: [1, 3, 5] }; // Mon, Wed, Fri
            const baseDate = new Date('2024-01-13T10:00:00Z'); // Saturday
            const nextDate = RecurrenceService.getNextWeekdayOccurrence(rule, baseDate);
            
            // Next Monday
            expect(nextDate!.getDay()).toBe(1);
            expect(nextDate!.getDate()).toBe(15);
        });
    });

    describe('createNextOccurrence', () => {
        it('should create a clone with next due date from TODAY (not original due date)', () => {
            const task: TodoItem = {
                id: 'task-1',
                title: 'Daily Standup',
                isChecked: false,
                priority: 2,
                isRecurring: true,
                recurrenceRule: { frequency: 'daily', interval: 1 },
                dueDate: new Date('2024-01-15'), // Original due date
                createdDate: new Date('2024-01-01'),
                updatedAt: new Date(),
                kanbanOrder: 1,
                attachments: []
            };

            // Simulate completing on a different date
            const completionDate = new Date('2024-01-20');
            const clone = RecurrenceService.createNextOccurrence(task, completionDate);

            expect(clone).toBeDefined();
            expect(clone!.id).not.toBe(task.id);
            expect(clone!.title).toBe(task.title);
            expect(clone!.isChecked).toBe(false);
            expect(clone!.isRecurring).toBe(true);
            expect(clone!.originalTaskId).toBe(task.id);
            // Next date should be Jan 21 (day after completion), not Jan 16
            expect(clone!.dueDate!.getDate()).toBe(21);
            expect(clone!.dueDate!.getMonth()).toBe(0);
            expect(clone!.dueDate!.getFullYear()).toBe(2024);
        });

        it('should handle overdue task: completing yesterday task creates tomorrow occurrence', () => {
            const task: TodoItem = {
                id: 'task-1',
                title: 'Overdue Daily Task',
                isChecked: false,
                priority: 2,
                isRecurring: true,
                recurrenceRule: { frequency: 'daily', interval: 1 },
                dueDate: new Date('2024-01-19'), // Yesterday
                createdDate: new Date('2024-01-01'),
                updatedAt: new Date(),
                kanbanOrder: 1,
                attachments: []
            };

            // Completing on Jan 20 (today)
            const completionDate = new Date('2024-01-20');
            const clone = RecurrenceService.createNextOccurrence(task, completionDate);

            // Next occurrence should be Jan 21 (tomorrow), not Jan 20
            expect(clone!.dueDate!.getDate()).toBe(21);
        });

        it('should handle early completion: completing tomorrow task creates day after tomorrow', () => {
            const task: TodoItem = {
                id: 'task-1',
                title: 'Future Task',
                isChecked: false,
                priority: 2,
                isRecurring: true,
                recurrenceRule: { frequency: 'daily', interval: 1 },
                dueDate: new Date('2024-01-25'), // 5 days from now
                createdDate: new Date('2024-01-01'),
                updatedAt: new Date(),
                kanbanOrder: 1,
                attachments: []
            };

            // Completing early on Jan 20
            const completionDate = new Date('2024-01-20');
            const clone = RecurrenceService.createNextOccurrence(task, completionDate);

            // Next occurrence should be Jan 21 (day after completion), not Jan 26
            expect(clone!.dueDate!.getDate()).toBe(21);
        });

        it('should return null for non-recurring task', () => {
            const task: TodoItem = {
                id: 'task-1',
                title: 'One-time task',
                isChecked: false,
                priority: 2,
                isRecurring: false,
                createdDate: new Date(),
                updatedAt: new Date(),
                kanbanOrder: 1,
                attachments: []
            };

            const clone = RecurrenceService.createNextOccurrence(task);
            expect(clone).toBeNull();
        });

        it('should return null if recurrence has ended', () => {
            const task: TodoItem = {
                id: 'task-1',
                title: 'Ended recurrence',
                isChecked: false,
                priority: 2,
                isRecurring: true,
                recurrenceRule: { 
                    frequency: 'daily', 
                    interval: 1, 
                    endDate: new Date('2024-01-10') 
                },
                dueDate: new Date('2024-01-10'),
                createdDate: new Date(),
                updatedAt: new Date(),
                kanbanOrder: 1,
                attachments: []
            };

            const clone = RecurrenceService.createNextOccurrence(task);
            expect(clone).toBeNull();
        });
    });

    describe('parseRecurrenceString', () => {
        it('should parse daily', () => {
            const rule = RecurrenceService.parseRecurrenceString('daily');
            expect(rule).toEqual({ frequency: 'daily', interval: 1 });
        });

        it('should parse every day', () => {
            const rule = RecurrenceService.parseRecurrenceString('every day');
            expect(rule).toEqual({ frequency: 'daily', interval: 1 });
        });

        it('should parse every N days', () => {
            const rule = RecurrenceService.parseRecurrenceString('every 3 days');
            expect(rule).toEqual({ frequency: 'custom', interval: 3, customUnit: 'days' });
        });

        it('should parse weekly', () => {
            const rule = RecurrenceService.parseRecurrenceString('weekly');
            expect(rule).toEqual({ frequency: 'weekly', interval: 1 });
        });

        it('should parse weekdays', () => {
            const rule = RecurrenceService.parseRecurrenceString('weekdays');
            expect(rule).toEqual({ frequency: 'weekdays' });
        });

        it('should parse once per weekday', () => {
            const rule = RecurrenceService.parseRecurrenceString('once per weekday');
            expect(rule).toEqual({ frequency: 'weekdays' });
        });

        it('should parse monthly', () => {
            const rule = RecurrenceService.parseRecurrenceString('monthly');
            expect(rule).toEqual({ frequency: 'monthly', interval: 1 });
        });

        it('should parse yearly', () => {
            const rule = RecurrenceService.parseRecurrenceString('yearly');
            expect(rule).toEqual({ frequency: 'yearly', interval: 1 });
        });

        it('should parse annually', () => {
            const rule = RecurrenceService.parseRecurrenceString('annually');
            expect(rule).toEqual({ frequency: 'yearly', interval: 1 });
        });

        it('should parse once a week', () => {
            const rule = RecurrenceService.parseRecurrenceString('once a week');
            expect(rule).toEqual({ frequency: 'weekly', interval: 1 });
        });

        it('should parse once a month', () => {
            const rule = RecurrenceService.parseRecurrenceString('once a month');
            expect(rule).toEqual({ frequency: 'monthly', interval: 1 });
        });

        it('should return null for invalid string', () => {
            const rule = RecurrenceService.parseRecurrenceString('invalid recurrence');
            expect(rule).toBeNull();
        });
    });

    describe('getRecurrenceDescription', () => {
        it('should describe daily recurrence', () => {
            const rule: RecurrenceRule = { frequency: 'daily', interval: 1 };
            expect(RecurrenceService.getRecurrenceDescription(rule)).toBe('Daily');
        });

        it('should describe every N days', () => {
            const rule: RecurrenceRule = { frequency: 'daily', interval: 3 };
            expect(RecurrenceService.getRecurrenceDescription(rule)).toBe('Every 3 days');
        });

        it('should describe weekly', () => {
            const rule: RecurrenceRule = { frequency: 'weekly', interval: 1 };
            expect(RecurrenceService.getRecurrenceDescription(rule)).toBe('Weekly');
        });

        it('should describe specific days', () => {
            const rule: RecurrenceRule = { frequency: 'weekly', daysOfWeek: [1, 3, 5] };
            expect(RecurrenceService.getRecurrenceDescription(rule)).toBe('Every Mon, Wed, Fri');
        });

        it('should describe weekdays', () => {
            const rule: RecurrenceRule = { frequency: 'weekdays' };
            expect(RecurrenceService.getRecurrenceDescription(rule)).toBe('Every weekday (Mon-Fri)');
        });

        it('should describe monthly', () => {
            const rule: RecurrenceRule = { frequency: 'monthly', interval: 1 };
            expect(RecurrenceService.getRecurrenceDescription(rule)).toBe('Monthly');
        });

        it('should describe yearly', () => {
            const rule: RecurrenceRule = { frequency: 'yearly', interval: 1 };
            expect(RecurrenceService.getRecurrenceDescription(rule)).toBe('Yearly');
        });

        it('should describe custom interval', () => {
            const rule: RecurrenceRule = { frequency: 'custom', interval: 2, customUnit: 'weeks' };
            expect(RecurrenceService.getRecurrenceDescription(rule)).toBe('Every 2 weeks');
        });

        it('should include end date in description', () => {
            const rule: RecurrenceRule = { 
                frequency: 'daily', 
                interval: 1,
                endDate: new Date('2024-12-31')
            };
            const desc = RecurrenceService.getRecurrenceDescription(rule);
            expect(desc).toContain('Daily');
            expect(desc).toContain('until');
            expect(desc).toContain('2024');
        });

        it('should include end date with weekly recurrence', () => {
            const rule: RecurrenceRule = { 
                frequency: 'weekly',
                endDate: new Date('2024-06-15')
            };
            const desc = RecurrenceService.getRecurrenceDescription(rule);
            expect(desc).toContain('Weekly');
            expect(desc).toContain('until');
        });

        it('should handle end date in the past for getNextDueDate', () => {
            const rule: RecurrenceRule = { 
                frequency: 'daily', 
                interval: 1,
                endDate: new Date('2024-01-10')
            };
            const baseDate = new Date('2024-01-15');
            const nextDate = RecurrenceService.getNextDueDate(rule, baseDate);
            
            expect(nextDate).toBeNull();
        });
    });
});
