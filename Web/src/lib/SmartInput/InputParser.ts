export interface ParsedInput {
    title: string;
    priority?: number;
    projectId?: string; // We'll return the project name slug for now
    tags?: string[];
    dueDate?: Date;
    recurrence?: string;
}

export class InputParser {
    static parse(input: string): ParsedInput {
        let title = input;
        let priority: number | undefined;
        let projectId: string | undefined;
        let tags: string[] = [];
        let dueDate: Date | undefined;
        let recurrence: string | undefined;

        // 1. Parse Priority (p1, p2, p3, p4)
        // Match p1-p4 at start or end of words, case insensitive
        const priorityRegex = /\b(p[1-4])\b/i;
        const priorityMatch = title.match(priorityRegex);
        if (priorityMatch) {
            const pStr = priorityMatch[1].toLowerCase();
            // Todoist: p1=4 (Red), p2=3 (Orange), p3=2 (Blue), p4=1 (Grey/Default)
            // But our app model might use 1=High. Let's stick to Todoist convention conversion if needed.
            // App Model: 1=Low? Let's check logic. 
            // Previous TaskDetailView used: P1=4, P2=3, P3=2, P4=1.
            const pMap: Record<string, number> = { 'p1': 4, 'p2': 3, 'p3': 2, 'p4': 1 };
            priority = pMap[pStr];
            title = title.replace(priorityRegex, '').trim();
        }

        // 2. Parse Project (#project)
        const projectRegex = /\s#(\w+)/;
        const projectMatch = title.match(projectRegex);
        if (projectMatch) {
            projectId = projectMatch[1]; // Return the name, caller maps to ID
            title = title.replace(projectRegex, '').trim();
        }

        // 3. Parse Tags (@tag)
        const tagRegex = /\s@(\w+)/g;
        const tagMatches = title.matchAll(tagRegex);
        for (const match of tagMatches) {
            tags.push(match[1]);
        }
        title = title.replace(tagRegex, '').trim();

        // 5. Parse Recurrence (every X)
        // "every day", "every 2 weeks", "every Friday"
        const recurrenceRegex = /\bevery\s+(\d+\s+)?(day|week|month|year|monday|tuesday|wednesday|thursday|friday|saturday|sunday)s?\b/i;
        const recurrenceMatch = title.match(recurrenceRegex);
        if (recurrenceMatch) {
            // Simplified rule format: "every [n] [unit]" or "every [day]"
            // We just store the string for now, backend/native handles expansion.
            // Or we normalize it.
            // Let's store the matched string as the rule.
            // Clean up: remove from title.
            // recurrenceMatch[0] is like "every 2 weeks"

            // Note: If "every" is found, we should also probably set the due date to the first occurrence?
            // "every Friday" -> Next Friday.
            // For now, simpler: Just extract the rule string.
            // But strict "smart" input usually sets the due date too.
            // Let's rely on the Date parser effectively handling "tomorrow" etc if present, 
            // OR if "every Friday" we calculate next friday.

            // For MVP/Robustness, let's just capture the rule and remove it from title.
            // The TaskInput/App logic sets isRecurring=true if recurrence is present.

            // Extract logic
            let rule = recurrenceMatch[0].toLowerCase();

            // Parse for due date calculation (bonus)
            if (!dueDate) {
                if (rule.includes('today')) dueDate = new Date();
                else if (rule.includes('tomorrow')) {
                    const d = new Date(); d.setDate(d.getDate() + 1); dueDate = d;
                }
                // more complex date math omitted for stability, just capturing rule.
            }

            title = title.replace(recurrenceRegex, '').trim();
            // Store as rule
            // We need to return this.
            // Variable `recurrence` needs to be defined in parse scope.
            // It is not defined in the original `parse` method scope in previous view, 
            // I need to check if I need to declare it.
            // Line 7 says `recurrence?: string;` in interface.
            // Line 12-16 in implementation: `let title... let priority...`
            // I need to add `let recurrence: string | undefined;`
        }

        // 4. Simple Date Parsing (Demo) - EXISTING CODE
        // "today", "tomorrow", "tmrw"
        const lowerTitle = title.toLowerCase();
        if (lowerTitle.includes('today')) {
            dueDate = new Date();
            title = title.replace(/\btoday\b/i, '').trim();
        } else if (lowerTitle.includes('tomorrow') || lowerTitle.includes('tmrw')) {
            const d = new Date();
            d.setDate(d.getDate() + 1);
            dueDate = d;
            title = title.replace(/\b(tomorrow|tmrw)\b/i, '').trim();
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
