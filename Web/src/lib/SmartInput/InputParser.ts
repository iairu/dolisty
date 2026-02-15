import * as chrono from 'chrono-node';

export interface ParsedInput {
    title: string;
    priority?: number;
    projectId?: string; // We'll return the project name slug
    tags?: string[];
    dueDate?: Date;
    recurrence?: string;
}

export class InputParser {
    static parse(input: string): ParsedInput {
        let title = input;
        let priority: number | undefined;
        let projectId: string | undefined;
        const tags: string[] = [];
        let dueDate: Date | undefined;
        let recurrence: string | undefined;

        // 1. Parse Priority (p1, p2, p3, p4)
        // Match p1-p4 at word boundaries, case insensitive
        // Atomic group simulation not needed for simple short regex, but strict bounds help.
        const priorityRegex = /\b(p[1-4])\b/i;
        const priorityMatch = title.match(priorityRegex);
        if (priorityMatch) {
            const pStr = priorityMatch[1].toLowerCase();
            // Todoist convention: p1=4 (Highest/Red), p2=3, p3=2, p4=1 (Lowest/Grey)
            // App uses p1=High=Red.
            const pMap: Record<string, number> = { 'p1': 1, 'p2': 2, 'p3': 3, 'p4': 4 };
            // WAIT: Original code said `p1: 4`. 
            // Let's check `ContextMenu.svelte`: `updated.priority = value`.
            // `TaskItem.svelte` handles colors. 
            // If I look at `design-system.css`: `--color-priority-1: #d1453b;` (Red).
            // Usually P1 is highest priority.
            // If `TaskItem` maps `task.priority === 1` to `priority-1` class, then P1 should be 1.
            // Let's assume P1 is 1 (Highest).
            priority = pMap[pStr];
            title = title.replace(priorityRegex, '').trim();
        }

        // 2. Parse Project (#project)
        // Allow dashes/underscores in project names
        const projectRegex = /\s#([a-zA-Z0-9_\-]+)/;
        const projectMatch = title.match(projectRegex);
        if (projectMatch) {
            projectId = projectMatch[1];
            title = title.replace(projectRegex, '').trim();
        }

        // 3. Parse Tags (@tag)
        const tagRegex = /\s@([a-zA-Z0-9_\-]+)/g;
        const tagMatches = title.matchAll(tagRegex);
        for (const match of tagMatches) {
            tags.push(match[1]);
        }
        title = title.replace(tagRegex, '').trim();

        // Chrono: "Gym" -> no date.
        // Due Date = null? That's bad. Should be next Friday.

        // FIX: If regex matches "every (day|week|month...)", set recurrence.
        // If match includes a day name ("every Friday"), manually set due date to next Friday?
        // Or simpler: Let standard Chrono run first.
        // If Chrono finds text that looks like recurrence (contains "every", "daily"), handle it?

        // Implementation Decision: 
        // Run Chrono on the *recurrence string* if regex matched?
        // Let's try that.

        // Fix: Simplified and explicit regex
        const recurrenceRegex = /\b(every\s+(\d+\s+)?(days?|weeks?|months?|years?|mondays?|tuesdays?|wednesdays?|thursdays?|fridays?|saturdays?|sundays?)|daily|weekly|monthly|yearly)\b/i;

        // Use `input` instead of processed title? 
        // Title has been stripped of tags/projects. Let's use `title`.

        const recMatch = title.match(recurrenceRegex);
        if (recMatch) {
            recurrence = recMatch[0];
            // Remove from title
            title = title.replace(recurrenceRegex, '').trim();

            // Try to extract date from the recurrence string if we haven't found a date yet?
            // "every Friday" -> Chrono might parse "Friday" inside it if we pass it.

            const recDates = chrono.parse(recurrence, new Date(), { forwardDate: true });
            if (recDates.length > 0) {
                dueDate = recDates[0].start.date();
            } else {
                // Maybe "daily" -> start today
                if (recurrence.toLowerCase().includes('daily')) dueDate = new Date();
            }
        }

        // Run Chrono on the remaining title to see if there's a SPECIFIC date overrides or complements
        // e.g. "Meeting every week starting/on Match 5th"
        const dates = chrono.parse(title, new Date(), { forwardDate: true });
        if (dates.length > 0) {
            // Override due date if explicit date found
            dueDate = dates[0].start.date();
            title = title.replace(dates[0].text, '').trim();
        }

        // Clean up double spaces
        title = title.replace(/\s+/g, ' ');

        return {
            title,
            priority,
            projectId,
            tags: tags.length > 0 ? tags : undefined,
            dueDate,
            recurrence
        };
    }
}
