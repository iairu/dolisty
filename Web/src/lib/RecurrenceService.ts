import type { TodoItem, RecurrenceRule } from './types';

/**
 * RecurrenceService handles the logic for recurring tasks.
 * When a recurring task is completed, it creates the next occurrence.
 */
export class RecurrenceService {
    /**
     * Calculate the next due date based on the recurrence rule
     */
    static getNextDueDate(rule: RecurrenceRule, fromDate: Date = new Date()): Date | null {
        const result = new Date(fromDate);

        switch (rule.frequency) {
            case 'hourly':
                result.setHours(result.getHours() + (rule.interval || 1));
                break;

            case 'daily':
                result.setDate(result.getDate() + (rule.interval || 1));
                break;

            case 'weekly':
                result.setDate(result.getDate() + 7);
                break;

            case 'monthly':
                result.setMonth(result.getMonth() + (rule.interval || 1));
                // Handle edge case: if current day > days in next month
                if (result.getDate() !== fromDate.getDate()) {
                    result.setDate(0); // Set to last day of previous month
                }
                break;

            case 'yearly':
                result.setFullYear(result.getFullYear() + (rule.interval || 1));
                break;

            case 'weekdays':
                // Skip to next weekday (Mon-Fri)
                result.setDate(result.getDate() + 1);
                while (result.getDay() === 0 || result.getDay() === 6) {
                    result.setDate(result.getDate() + 1);
                }
                break;

            case 'custom':
                if (rule.interval && rule.customUnit) {
                    switch (rule.customUnit) {
                        case 'hours':
                            result.setHours(result.getHours() + rule.interval);
                            break;
                        case 'days':
                            result.setDate(result.getDate() + rule.interval);
                            break;
                        case 'weeks':
                            result.setDate(result.getDate() + (rule.interval * 7));
                            break;
                        case 'months':
                            result.setMonth(result.getMonth() + rule.interval);
                            break;
                        case 'years':
                            result.setFullYear(result.getFullYear() + rule.interval);
                            break;
                    }
                }
                break;
        }

        // Check if we've passed the end date
        if (rule.endDate && result > rule.endDate) {
            return null;
        }

        return result;
    }

    /**
     * Get the next occurrence date for specific days of week
     */
    static getNextWeekdayOccurrence(rule: RecurrenceRule, fromDate: Date = new Date()): Date | null {
        if (!rule.daysOfWeek || rule.daysOfWeek.length === 0) {
            return null;
        }

        const result = new Date(fromDate);
        const currentDay = result.getDay();

        // Find the next matching day of week
        let daysToAdd = 7; // Default to a week
        for (const day of rule.daysOfWeek) {
            let diff = day - currentDay;
            if (diff <= 0) {
                diff += 7;
            }
            if (diff < daysToAdd) {
                daysToAdd = diff;
            }
        }

        result.setDate(result.getDate() + daysToAdd);

        // Check if we've passed the end date
        if (rule.endDate && result > rule.endDate) {
            return null;
        }

        return result;
    }

    /**
     * Create a clone of a recurring task for the next occurrence
     * The next due date is calculated from TODAY (when completed), not from the original due date
     */
    static createNextOccurrence(task: TodoItem, fromDate: Date = new Date()): TodoItem | null {
        if (!task.isRecurring || !task.recurrenceRule) {
            return null;
        }

        const rule = task.recurrenceRule;
        let nextDueDate: Date | null;

        // For tasks with specific days of week, use that logic
        if (rule.frequency === 'weekdays' && rule.daysOfWeek) {
            nextDueDate = this.getNextWeekdayOccurrence(rule, fromDate);
        } else {
            // Calculate from today (fromDate), not from the original due date
            nextDueDate = this.getNextDueDate(rule, fromDate);
        }

        if (!nextDueDate) {
            // Recurrence has ended
            return null;
        }

        // Create a clone of the task
        const clone: TodoItem = {
            ...task,
            id: crypto.randomUUID(),
            title: task.title,
            notes: task.notes,
            isChecked: false,
            isRecurring: true,
            recurrenceRule: rule,
            dueDate: nextDueDate,
            dueTime: task.dueTime, // Preserve the time of day
            createdDate: new Date(),
            updatedAt: new Date(),
            originalTaskId: task.id, // Link back to original
            hlc_timestamp: undefined,
            title_modified_at: undefined,
            status_modified_at: undefined,
            // Clear parent-child relationship for the clone
            parentId: undefined,
            // Reset kanban order
            kanbanOrder: Date.now(),
        };

        return clone;
    }

    /**
     * Generate virtual occurrences of a recurring task between startDate and endDate.
     * Starts from the task's current dueDate.
     */
    static generateOccurrences(task: TodoItem, startDate: Date, endDate: Date): TodoItem[] {
        if (!task.isRecurring || !task.recurrenceRule || !task.dueDate) {
            return [];
        }

        const occurrences: TodoItem[] = [];
        let currentDate = new Date(task.dueDate);

        // Normalize time for comparison
        currentDate.setHours(0, 0, 0, 0);

        const start = new Date(startDate);
        start.setHours(0, 0, 0, 0);

        const end = new Date(endDate);
        end.setHours(23, 59, 59, 999);

        // Ensure we don't start before the task's actual due date
        if (currentDate > end) {
            return [];
        }

        let iterations = 0;
        const maxIterations = 1000; // safeguard

        while (currentDate <= end && iterations < maxIterations) {
            iterations++;

            if (currentDate >= start) {
                // If it's strictly *after* the original due date, or if we want to emit it anyway
                // We only emit virtuals that are strictly in the future relative to the base task,
                // to avoid duplicating the base task which is already in the `tasks` array.
                const originalDate = new Date(task.dueDate);
                originalDate.setHours(0, 0, 0, 0);

                if (currentDate.getTime() > originalDate.getTime()) {
                    occurrences.push({
                        ...task,
                        id: `${task.id}-occurrence-${currentDate.getTime()}`,
                        dueDate: new Date(currentDate), // clone
                        _isVirtualOccurrence: true // Optional flag for UI
                    } as TodoItem & { _isVirtualOccurrence?: boolean });
                }
            }

            // Calculate next
            const rule = task.recurrenceRule;
            let next: Date | null;
            if (rule.frequency === 'weekdays' && rule.daysOfWeek) {
                next = this.getNextWeekdayOccurrence(rule, currentDate);
            } else {
                next = this.getNextDueDate(rule, currentDate);
            }

            if (!next || next.getTime() === currentDate.getTime()) {
                break;
            }

            currentDate = next;
            currentDate.setHours(0, 0, 0, 0);
        }

        return occurrences;
    }

    /**
     * Parse a human-readable recurrence string into a RecurrenceRule
     */
    static parseRecurrenceString(input: string): RecurrenceRule | null {
        const normalized = input.toLowerCase().trim();

        // Hourly patterns
        if (normalized === 'hourly' || normalized === 'every hour') {
            return { frequency: 'hourly', interval: 1 };
        }

        // Every N hours
        const hoursMatch = normalized.match(/^every\s+(\d+)\s+hours?$/);
        if (hoursMatch) {
            return { frequency: 'custom', interval: parseInt(hoursMatch[1]), customUnit: 'hours' };
        }

        // Daily patterns
        if (normalized === 'daily' || normalized === 'every day') {
            return { frequency: 'daily', interval: 1 };
        }

        // Every N days
        const daysMatch = normalized.match(/^every\s+(\d+)\s+days?$/);
        if (daysMatch) {
            return { frequency: 'custom', interval: parseInt(daysMatch[1]), customUnit: 'days' };
        }

        // Weekly patterns
        if (normalized === 'weekly' || normalized === 'every week') {
            return { frequency: 'weekly', interval: 1 };
        }

        // Every N weeks
        const weeksMatch = normalized.match(/^every\s+(\d+)\s+weeks?$/);
        if (weeksMatch) {
            return { frequency: 'custom', interval: parseInt(weeksMatch[1]), customUnit: 'weeks' };
        }

        // Weekdays only
        if (normalized === 'weekdays' || normalized === 'every weekday' || normalized === 'once per weekday') {
            return { frequency: 'weekdays' };
        }

        // Specific days of week (e.g., "every monday", "every monday and wednesday")
        const dayNames = ['sunday', 'monday', 'tuesday', 'wednesday', 'thursday', 'friday', 'saturday'];
        const dayPattern = new RegExp(`every\\s+(${dayNames.join('|')})(?:\\s+and\\s+(${dayNames.join('|')}))*`, 'i');
        const dayMatch = normalized.match(dayPattern);
        if (dayMatch) {
            const daysOfWeek: number[] = [];
            for (let i = 0; i < dayNames.length; i++) {
                if (normalized.includes(dayNames[i])) {
                    daysOfWeek.push(i);
                }
            }
            if (daysOfWeek.length > 0) {
                return { frequency: 'weekly', daysOfWeek };
            }
        }

        // Monthly patterns
        if (normalized === 'monthly' || normalized === 'every month') {
            return { frequency: 'monthly', interval: 1 };
        }

        // Every N months
        const monthsMatch = normalized.match(/^every\s+(\d+)\s+months?$/);
        if (monthsMatch) {
            return { frequency: 'custom', interval: parseInt(monthsMatch[1]), customUnit: 'months' };
        }

        // Yearly patterns
        if (normalized === 'yearly' || normalized === 'annually' || normalized === 'every year') {
            return { frequency: 'yearly', interval: 1 };
        }

        // Every N years
        const yearsMatch = normalized.match(/^every\s+(\d+)\s+years?$/);
        if (yearsMatch) {
            return { frequency: 'custom', interval: parseInt(yearsMatch[1]), customUnit: 'years' };
        }

        // Once a week
        if (normalized === 'once a week') {
            return { frequency: 'weekly', interval: 1 };
        }

        // Once a month
        if (normalized === 'once a month') {
            return { frequency: 'monthly', interval: 1 };
        }

        return null;
    }

    /**
     * Get a human-readable description of the recurrence rule
     */
    static getRecurrenceDescription(rule: RecurrenceRule): string {
        let description = '';

        switch (rule.frequency) {
            case 'hourly':
                description = rule.interval && rule.interval > 1
                    ? `Every ${rule.interval} hours`
                    : 'Hourly';
                break;
            case 'daily':
                description = rule.interval && rule.interval > 1
                    ? `Every ${rule.interval} days`
                    : 'Daily';
                break;
            case 'weekly':
                if (rule.daysOfWeek && rule.daysOfWeek.length > 0) {
                    const dayNames = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
                    const days = rule.daysOfWeek.map(d => dayNames[d]).join(', ');
                    description = `Every ${days}`;
                } else {
                    description = rule.interval && rule.interval > 1
                        ? `Every ${rule.interval} weeks`
                        : 'Weekly';
                }
                break;
            case 'monthly':
                description = rule.interval && rule.interval > 1
                    ? `Every ${rule.interval} months`
                    : 'Monthly';
                break;
            case 'yearly':
                description = rule.interval && rule.interval > 1
                    ? `Every ${rule.interval} years`
                    : 'Yearly';
                break;
            case 'weekdays':
                description = 'Every weekday (Mon-Fri)';
                break;
            case 'custom':
                if (rule.customUnit && rule.interval) {
                    const unit = rule.interval === 1 ? rule.customUnit.slice(0, -1) : rule.customUnit;
                    description = `Every ${rule.interval} ${unit}`;
                } else {
                    description = 'Custom';
                }
                break;
            default:
                description = 'Recurring';
        }

        // Add time if specified
        if (rule.time) {
            const timeStr = this.formatTimeForDisplay(rule.time);
            description += ` at ${timeStr}`;
        }

        // Add end date if specified
        if (rule.endDate) {
            const endDate = new Date(rule.endDate);
            const endStr = endDate.toLocaleDateString(undefined, { month: 'short', day: 'numeric', year: 'numeric' });
            description += ` until ${endStr}`;
        }

        return description;
    }

    /**
     * Format time from HH:MM to readable format (e.g., "09:00" -> "9:00 AM")
     */
    static formatTimeForDisplay(time: string): string {
        if (!time) return '';
        const [hours, minutes] = time.split(':').map(Number);
        const ampm = hours >= 12 ? 'PM' : 'AM';
        const displayHours = hours % 12 || 12;
        const displayMinutes = minutes === 0 ? '' : `:${minutes.toString().padStart(2, '0')}`;
        return `${displayHours}${displayMinutes} ${ampm}`;
    }

    /**
     * Parse time string to HH:MM format (e.g., "9am" -> "09:00", "2:30pm" -> "14:30")
     */
    static parseTimeString(timeStr: string): string | null {
        const normalized = timeStr.toLowerCase().trim();

        // Match patterns like "9am", "9:00am", "9:30 pm", "14:30", "2pm"
        const timeRegex = /^(\d{1,2})(?::(\d{2}))?\s*(am|pm)?$/i;
        const match = normalized.match(timeRegex);

        if (!match) return null;

        let hours = parseInt(match[1]);
        const minutes = match[2] ? parseInt(match[2]) : 0;
        const ampm = match[3]?.toLowerCase();

        // Validate based on whether am/pm is specified
        if (ampm) {
            // With am/pm: hours should be 1-12
            if (hours < 1 || hours > 12 || minutes < 0 || minutes > 59) {
                return null;
            }
            // Convert to 24-hour format
            if (ampm === 'pm' && hours !== 12) {
                hours += 12;
            } else if (ampm === 'am' && hours === 12) {
                hours = 0;
            }
        } else {
            // Without am/pm: assume 24-hour format, hours 0-23
            if (hours < 0 || hours > 23 || minutes < 0 || minutes > 59) {
                return null;
            }
        }

        return `${hours.toString().padStart(2, '0')}:${minutes.toString().padStart(2, '0')}`;
    }

    /**
     * Check if a recurring task should create a new occurrence today
     */
    static shouldCreateOccurrenceToday(task: TodoItem, today: Date = new Date()): boolean {
        if (!task.isRecurring || !task.recurrenceRule || !task.dueDate) {
            return false;
        }

        const rule = task.recurrenceRule;
        const dueDate = new Date(task.dueDate);

        // Normalize to start of day
        today.setHours(0, 0, 0, 0);
        dueDate.setHours(0, 0, 0, 0);

        // Task is due today or earlier and is being completed
        return dueDate <= today;
    }
}
