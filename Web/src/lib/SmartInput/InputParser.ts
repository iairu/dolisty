import * as chrono from 'chrono-node';
import type { RecurrenceRule } from '../types';
import { RecurrenceService } from '../RecurrenceService';

export interface ParsedInput {
    title: string;
    priority?: number;
    projectId?: string; // We'll return the project name slug
    tags?: string[];
    dueDate?: Date;
    dueTime?: string; // Time in HH:MM format
    isRecurring?: boolean;
    recurrenceRule?: RecurrenceRule;
    recurrence?: string; // Legacy field for backward compatibility - stores the original recurrence string
}

export class InputParser {
    static parse(input: string): ParsedInput {
        let title = input;
        let priority: number | undefined;
        let projectId: string | undefined;
        const tags: string[] = [];
        let dueDate: Date | undefined;
        let dueTime: string | undefined;
        let isRecurring: boolean | undefined;
        let recurrenceRule: RecurrenceRule | undefined;

        // 1. Parse Priority (p1, p2, p3, p4)
        const priorityRegex = /\b(p[1-4])\b/i;
        const priorityMatch = title.match(priorityRegex);
        if (priorityMatch) {
            const pStr = priorityMatch[1].toLowerCase();
            const pMap: Record<string, number> = { 'p1': 1, 'p2': 2, 'p3': 3, 'p4': 4 };
            priority = pMap[pStr];
            title = title.replace(priorityRegex, '').trim();
        }

        // 2. Parse Project (#project)
        const projectRegex = /(?:^|\s)#([a-zA-Z0-9_\-]+)/;
        const projectMatch = title.match(projectRegex);
        if (projectMatch) {
            projectId = projectMatch[1];
            title = title.replace(projectRegex, '').trim();
        }

        // 3. Parse Tags (@tag)
        const tagRegex = /(?:^|\s)@([a-zA-Z0-9_\-]+)/g;
        const tagMatches = title.matchAll(tagRegex);
        for (const match of tagMatches) {
            tags.push(match[1]);
        }
        title = title.replace(tagRegex, '').trim();

        // 4. Parse time (at 9am, at 2:30pm, 7am, 2:30pm, etc.)
        // First try with "at" keyword
        const timeWithAtRegex = /\bat\s+(\d{1,2}(?::\d{2})?\s*(?:am|pm)?)\b/i;
        const timeWithAtMatch = title.match(timeWithAtRegex);
        
        // Then try without "at" keyword (e.g., "7am", "2:30pm")
        const timeWithoutAtRegex = /\b(\d{1,2}(?::\d{2})?\s*(?:am|pm))\b/i;
        const timeWithoutAtMatch = title.match(timeWithoutAtRegex);
        
        const timeMatch = timeWithAtMatch || timeWithoutAtMatch;
        if (timeMatch) {
            const timeStr = timeMatch[1];
            dueTime = RecurrenceService.parseTimeString(timeStr) || undefined;
            if (dueTime) {
                // Remove the matched time expression from title
                const regexToUse = timeWithAtMatch ? timeWithAtRegex : timeWithoutAtRegex;
                title = title.replace(regexToUse, '').trim();
            }
        }

        // 5. Parse recurrence patterns
        const recurrenceRegex = /\b(every\s+(\d+\s+)?(hours?|days?|weeks?|months?|years?|mondays?|tuesdays?|wednesdays?|thursdays?|fridays?|saturdays?|sundays?)|daily|weekly|monthly|yearly|weekdays|once a (week|month)|annually|hourly)\b/i;
        const recMatch = title.match(recurrenceRegex);
        let recurrenceString: string | undefined;
        if (recMatch) {
            const recString = recMatch[0];
            recurrenceString = recString; // Store for legacy field
            recurrenceRule = RecurrenceService.parseRecurrenceString(recString);
            if (recurrenceRule) {
                isRecurring = true;
                title = title.replace(recurrenceRegex, '').trim();

                // Set initial due date based on recurrence
                if (recurrenceRule.frequency === 'hourly' || (recurrenceRule.frequency === 'custom' && recurrenceRule.customUnit === 'hours')) {
                    // For hourly, set to next hour
                    dueDate = new Date();
                    dueDate.setMinutes(0, 0, 0);
                    if (recurrenceRule.interval) {
                        dueDate.setHours(dueDate.getHours() + recurrenceRule.interval);
                    } else {
                        dueDate.setHours(dueDate.getHours() + 1);
                    }
                } else if (recurrenceRule.frequency === 'weekdays') {
                    // For weekdays, set to today if it's a weekday, otherwise next weekday
                    const today = new Date();
                    const day = today.getDay();
                    if (day === 0) { // Sunday
                        today.setDate(today.getDate() + 1);
                    } else if (day === 6) { // Saturday
                        today.setDate(today.getDate() + 2);
                    }
                    dueDate = today;
                } else if (recurrenceRule.frequency === 'daily') {
                    dueDate = new Date();
                } else {
                    // Use chrono to parse the recurrence for initial date
                    const recDates = chrono.parse(recString, new Date(), { forwardDate: true });
                    if (recDates.length > 0) {
                        dueDate = recDates[0].start.date();
                    } else {
                        dueDate = new Date();
                    }
                }
            }
        }

        // 6. Run Chrono on the remaining title to see if there's a SPECIFIC date
        const dates = chrono.parse(title, new Date(), { forwardDate: true });
        if (dates.length > 0) {
            // Override due date if explicit date found
            dueDate = dates[0].start.date();
            title = title.replace(dates[0].text, '').trim();
        }

        // Clean up double spaces
        title = title.replace(/\s+/g, ' ').trim();

        return {
            title,
            priority,
            projectId,
            tags: tags.length > 0 ? tags : undefined,
            dueDate,
            dueTime,
            isRecurring,
            recurrenceRule,
            recurrence: recurrenceString
        };
    }
}
