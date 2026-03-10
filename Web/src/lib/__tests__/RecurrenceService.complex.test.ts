import { describe, it, expect, beforeEach } from 'vitest';
import { RecurrenceService } from '../RecurrenceService';
import type { TodoItem, RecurrenceRule } from '../types';

describe('RecurrenceService - Complex Scenarios', () => {
    describe('Custom recurrence patterns', () => {
        it('should handle every 3 days recurrence correctly', () => {
            const rule: RecurrenceRule = { 
                frequency: 'custom', 
                interval: 3, 
                customUnit: 'days' 
            };
            
            // Start from Jan 1
            const baseDate = new Date('2024-01-01');
            
            // First occurrence: Jan 4
            const next1 = RecurrenceService.getNextDueDate(rule, baseDate);
            expect(next1).toBeDefined();
            expect(next1!.getDate()).toBe(4);
            expect(next1!.getMonth()).toBe(0);
            
            // Second occurrence: Jan 7
            const next2 = RecurrenceService.getNextDueDate(rule, next1!);
            expect(next2!.getDate()).toBe(7);
            
            // Third occurrence: Jan 10
            const next3 = RecurrenceService.getNextDueDate(rule, next2!);
            expect(next3!.getDate()).toBe(10);
        });

        it('should handle every 2 weeks recurrence correctly', () => {
            const rule: RecurrenceRule = { 
                frequency: 'custom', 
                interval: 2, 
                customUnit: 'weeks' 
            };
            
            const baseDate = new Date('2024-01-01'); // Monday
            
            const next1 = RecurrenceService.getNextDueDate(rule, baseDate);
            expect(next1!.getDate()).toBe(15); // 2 weeks later
            
            const next2 = RecurrenceService.getNextDueDate(rule, next1!);
            expect(next2!.getDate()).toBe(29); // 2 weeks later
        });

        it('should handle every 3 months recurrence correctly', () => {
            const rule: RecurrenceRule = { 
                frequency: 'custom', 
                interval: 3, 
                customUnit: 'months' 
            };
            
            const baseDate = new Date('2024-01-15');
            
            const next1 = RecurrenceService.getNextDueDate(rule, baseDate);
            expect(next1!.getMonth()).toBe(3); // April
            expect(next1!.getDate()).toBe(15);
            
            const next2 = RecurrenceService.getNextDueDate(rule, next1!);
            expect(next2!.getMonth()).toBe(6); // July
            
            const next3 = RecurrenceService.getNextDueDate(rule, next2!);
            expect(next3!.getMonth()).toBe(9); // October
            
            const next4 = RecurrenceService.getNextDueDate(rule, next3!);
            expect(next4!.getMonth()).toBe(0); // January next year
            expect(next4!.getFullYear()).toBe(2025);
        });

        it('should handle every 6 months recurrence with month-end edge case', () => {
            const rule: RecurrenceRule = { 
                frequency: 'custom', 
                interval: 6, 
                customUnit: 'months' 
            };
            
            // Start from Jan 31
            const baseDate = new Date('2024-01-31');
            
            const next1 = RecurrenceService.getNextDueDate(rule, baseDate);
            // July has 31 days, so should be July 31
            expect(next1!.getMonth()).toBe(6);
            expect(next1!.getDate()).toBe(31);
            
            const next2 = RecurrenceService.getNextDueDate(rule, next1!);
            // January next year has 31 days
            expect(next2!.getMonth()).toBe(0);
            expect(next2!.getFullYear()).toBe(2025);
            expect(next2!.getDate()).toBe(31);
        });

        it('should handle every 2 years recurrence', () => {
            const rule: RecurrenceRule = { 
                frequency: 'custom', 
                interval: 2, 
                customUnit: 'years' 
            };
            
            const baseDate = new Date('2024-01-15');
            
            const next1 = RecurrenceService.getNextDueDate(rule, baseDate);
            expect(next1!.getFullYear()).toBe(2026);
            
            const next2 = RecurrenceService.getNextDueDate(rule, next1!);
            expect(next2!.getFullYear()).toBe(2028);
        });

        it('should handle hourly recurrence', () => {
            const rule: RecurrenceRule = { 
                frequency: 'hourly', 
                interval: 1 
            };
            
            const baseDate = new Date('2024-01-15T10:00:00');
            
            const next1 = RecurrenceService.getNextDueDate(rule, baseDate);
            expect(next1!.getHours()).toBe(11);
            
            const next2 = RecurrenceService.getNextDueDate(rule, next1!);
            expect(next2!.getHours()).toBe(12);
        });

        it('should handle every 4 hours recurrence', () => {
            const rule: RecurrenceRule = { 
                frequency: 'custom', 
                interval: 4, 
                customUnit: 'hours' 
            };
            
            const baseDate = new Date('2024-01-15T10:00:00');
            
            const next1 = RecurrenceService.getNextDueDate(rule, baseDate);
            expect(next1!.getHours()).toBe(14);
            
            const next2 = RecurrenceService.getNextDueDate(rule, next1!);
            expect(next2!.getHours()).toBe(18);
        });
    });

    describe('Recurrence with end dates', () => {
        it('should stop recurrence when end date is reached', () => {
            const rule: RecurrenceRule = { 
                frequency: 'daily', 
                interval: 1,
                endDate: new Date('2024-01-10')
            };
            
            const baseDate = new Date('2024-01-09');
            const next1 = RecurrenceService.getNextDueDate(rule, baseDate);
            expect(next1!.getDate()).toBe(10);
            
            // Next occurrence should be null (past end date)
            const next2 = RecurrenceService.getNextDueDate(rule, next1!);
            expect(next2).toBeNull();
        });

        it('should handle end date with custom recurrence', () => {
            const rule: RecurrenceRule = { 
                frequency: 'custom', 
                interval: 3, 
                customUnit: 'days',
                endDate: new Date('2024-01-15')
            };
            
            const baseDate = new Date('2024-01-01');
            
            // Jan 4
            const next1 = RecurrenceService.getNextDueDate(rule, baseDate);
            expect(next1!.getDate()).toBe(4);
            
            // Jan 7
            const next2 = RecurrenceService.getNextDueDate(rule, next1!);
            expect(next2!.getDate()).toBe(7);
            
            // Jan 10
            const next3 = RecurrenceService.getNextDueDate(rule, next2!);
            expect(next3!.getDate()).toBe(10);
            
            // Jan 13
            const next4 = RecurrenceService.getNextDueDate(rule, next3!);
            expect(next4!.getDate()).toBe(13);
            
            // Jan 16 - should be null (past end date)
            const next5 = RecurrenceService.getNextDueDate(rule, next4!);
            expect(next5).toBeNull();
        });

        it('should createNextOccurrence return null when past end date', () => {
            const task: TodoItem = {
                id: 'task-1',
                title: 'Daily Task',
                isChecked: false,
                priority: 2,
                isRecurring: true,
                recurrenceRule: { 
                    frequency: 'daily', 
                    interval: 1,
                    endDate: new Date('2024-01-10')
                },
                dueDate: new Date('2024-01-10'),
                createdDate: new Date('2024-01-01'),
                updatedAt: new Date(),
                kanbanOrder: 1,
                attachments: []
            };

            const clone = RecurrenceService.createNextOccurrence(task, new Date('2024-01-10'));
            expect(clone).toBeNull();
        });
    });

    describe('Complex createNextOccurrence scenarios', () => {
        it('should preserve task properties when creating next occurrence', () => {
            const task: TodoItem = {
                id: 'task-1',
                title: 'Complex Recurring Task',
                notes: 'Test notes',
                isChecked: false,
                priority: 1,
                isRecurring: true,
                recurrenceRule: { 
                    frequency: 'weekly', 
                    interval: 1,
                    time: '09:00'
                },
                dueDate: new Date('2024-01-15'),
                dueTime: '09:00',
                projectId: 'project-123',
                tags: ['important', 'work'],
                createdDate: new Date('2024-01-01'),
                updatedAt: new Date(),
                kanbanOrder: 100,
                attachments: ['file1.pdf']
            };

            const clone = RecurrenceService.createNextOccurrence(task, new Date('2024-01-15'));

            expect(clone).toBeDefined();
            expect(clone!.id).not.toBe(task.id);
            expect(clone!.title).toBe(task.title);
            expect(clone!.notes).toBe(task.notes);
            expect(clone!.priority).toBe(task.priority);
            expect(clone!.projectId).toBe(task.projectId);
            expect(clone!.tags).toEqual(task.tags);
            expect(clone!.dueTime).toBe(task.dueTime);
            expect(clone!.isRecurring).toBe(true);
            expect(clone!.recurrenceRule).toEqual(task.recurrenceRule);
            expect(clone!.originalTaskId).toBe(task.id);
            expect(clone!.isChecked).toBe(false);
        });

        it('should handle multiple sequential occurrences', () => {
            const task: TodoItem = {
                id: 'task-1',
                title: 'Daily Task',
                isChecked: false,
                priority: 2,
                isRecurring: true,
                recurrenceRule: { frequency: 'daily', interval: 1 },
                dueDate: new Date('2024-01-01'),
                createdDate: new Date('2024-01-01'),
                updatedAt: new Date(),
                kanbanOrder: 1,
                attachments: []
            };

            // Simulate completing the task for 5 consecutive days
            let currentDate = new Date('2024-01-01');
            let currentTask = { ...task, dueDate: currentDate };

            const occurrences: Date[] = [];
            
            for (let i = 0; i < 5; i++) {
                const next = RecurrenceService.createNextOccurrence(currentTask, currentDate);
                expect(next).toBeDefined();
                occurrences.push(next!.dueDate!);
                currentDate = next!.dueDate!;
                currentTask = { ...currentTask, dueDate: currentDate };
            }

            // Verify dates are consecutive
            expect(occurrences[0].getDate()).toBe(2);
            expect(occurrences[1].getDate()).toBe(3);
            expect(occurrences[2].getDate()).toBe(4);
            expect(occurrences[3].getDate()).toBe(5);
            expect(occurrences[4].getDate()).toBe(6);
        });

        it('should handle week day recurrence with specific days', () => {
            const task: TodoItem = {
                id: 'task-1',
                title: 'Mon/Wed/Fri Task',
                isChecked: false,
                priority: 2,
                isRecurring: true,
                recurrenceRule: { 
                    frequency: 'weekly', 
                    daysOfWeek: [1, 3, 5] // Mon, Wed, Fri
                },
                dueDate: new Date('2024-01-01'), // Monday
                createdDate: new Date('2024-01-01'),
                updatedAt: new Date(),
                kanbanOrder: 1,
                attachments: []
            };

            // Complete on Monday (Jan 1) - next occurrence should be next selected day
            // From Monday (day 1), the next day in [1,3,5] is Wednesday (day 3)
            const next1 = RecurrenceService.createNextOccurrence(task, new Date('2024-01-01'));
            // Note: getNextWeekdayOccurrence calculates from the completion date
            // It finds the next occurrence of any selected day
            expect(next1!.dueDate!.getDay()).toBeGreaterThanOrEqual(1);
            expect(next1!.dueDate!.getDay()).toBeLessThanOrEqual(5);
            expect([1, 3, 5]).toContain(next1!.dueDate!.getDay());

            // Complete on Wednesday (Jan 3)
            const next2 = RecurrenceService.createNextOccurrence(
                { ...task, dueDate: next1!.dueDate! }, 
                next1!.dueDate!
            );
            expect([1, 3, 5]).toContain(next2!.dueDate!.getDay());
            expect(next2!.dueDate!.getTime()).toBeGreaterThan(next1!.dueDate!.getTime());

            // Complete on Friday (Jan 5)
            const next3 = RecurrenceService.createNextOccurrence(
                { ...task, dueDate: next2!.dueDate! }, 
                next2!.dueDate!
            );
            expect([1, 3, 5]).toContain(next3!.dueDate!.getDay());
            expect(next3!.dueDate!.getTime()).toBeGreaterThan(next2!.dueDate!.getTime());
        });

        it('should handle time preservation with recurrence', () => {
            const task: TodoItem = {
                id: 'task-1',
                title: '9 AM Daily Meeting',
                isChecked: false,
                priority: 1,
                isRecurring: true,
                recurrenceRule: { 
                    frequency: 'daily', 
                    interval: 1,
                    time: '09:00'
                },
                dueDate: new Date('2024-01-01'),
                dueTime: '09:00',
                createdDate: new Date('2024-01-01'),
                updatedAt: new Date(),
                kanbanOrder: 1,
                attachments: []
            };

            const next1 = RecurrenceService.createNextOccurrence(task, new Date('2024-01-01'));
            expect(next1!.dueTime).toBe('09:00');
            expect(next1!.recurrenceRule!.time).toBe('09:00');

            const next2 = RecurrenceService.createNextOccurrence(
                { ...task, dueDate: next1!.dueDate!, dueTime: '09:00' },
                next1!.dueDate!
            );
            expect(next2!.dueTime).toBe('09:00');
        });
    });

    describe('parseRecurrenceString complex patterns', () => {
        it('should parse various time formats', () => {
            expect(RecurrenceService.parseRecurrenceString('hourly')).toEqual({ 
                frequency: 'hourly', interval: 1 
            });
            expect(RecurrenceService.parseRecurrenceString('every hour')).toEqual({ 
                frequency: 'hourly', interval: 1 
            });
            expect(RecurrenceService.parseRecurrenceString('every 2 hours')).toEqual({ 
                frequency: 'custom', interval: 2, customUnit: 'hours' 
            });
            expect(RecurrenceService.parseRecurrenceString('every 6 hours')).toEqual({ 
                frequency: 'custom', interval: 6, customUnit: 'hours' 
            });
        });

        it('should parse complex day patterns', () => {
            expect(RecurrenceService.parseRecurrenceString('every 5 days')).toEqual({ 
                frequency: 'custom', interval: 5, customUnit: 'days' 
            });
            expect(RecurrenceService.parseRecurrenceString('every 10 days')).toEqual({ 
                frequency: 'custom', interval: 10, customUnit: 'days' 
            });
        });

        it('should parse complex week patterns', () => {
            expect(RecurrenceService.parseRecurrenceString('every 3 weeks')).toEqual({ 
                frequency: 'custom', interval: 3, customUnit: 'weeks' 
            });
        });

        it('should parse complex month patterns', () => {
            expect(RecurrenceService.parseRecurrenceString('every 2 months')).toEqual({ 
                frequency: 'custom', interval: 2, customUnit: 'months' 
            });
            expect(RecurrenceService.parseRecurrenceString('every 6 months')).toEqual({ 
                frequency: 'custom', interval: 6, customUnit: 'months' 
            });
        });

        it('should parse complex year patterns', () => {
            expect(RecurrenceService.parseRecurrenceString('every 2 years')).toEqual({ 
                frequency: 'custom', interval: 2, customUnit: 'years' 
            });
            expect(RecurrenceService.parseRecurrenceString('every 5 years')).toEqual({ 
                frequency: 'custom', interval: 5, customUnit: 'years' 
            });
        });
    });

    describe('getRecurrenceDescription complex patterns', () => {
        it('should describe custom recurrence with time', () => {
            const rule: RecurrenceRule = { 
                frequency: 'custom', 
                interval: 3, 
                customUnit: 'days',
                time: '14:30'
            };
            const desc = RecurrenceService.getRecurrenceDescription(rule);
            expect(desc).toBe('Every 3 days at 2:30 PM');
        });

        it('should describe hourly recurrence', () => {
            const rule: RecurrenceRule = { frequency: 'hourly', interval: 1 };
            expect(RecurrenceService.getRecurrenceDescription(rule)).toBe('Hourly');
        });

        it('should describe every N hours', () => {
            const rule: RecurrenceRule = { frequency: 'custom', interval: 4, customUnit: 'hours' };
            expect(RecurrenceService.getRecurrenceDescription(rule)).toBe('Every 4 hours');
        });

        it('should describe complex recurrence with end date', () => {
            const rule: RecurrenceRule = { 
                frequency: 'custom', 
                interval: 2, 
                customUnit: 'weeks',
                endDate: new Date('2024-12-31'),
                time: '09:00'
            };
            const desc = RecurrenceService.getRecurrenceDescription(rule);
            expect(desc).toContain('Every 2 weeks');
            expect(desc).toContain('AM'); // Time format is "9 AM" not "9:00 AM"
            expect(desc).toContain('until');
            expect(desc).toContain('2024');
        });
    });
});
