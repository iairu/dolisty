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

        // 4. Simple Date Parsing (Demo)
        // "today", "tomorrow", "tmrw"
        const lowerTitle = title.toLowerCase();
        if (lowerTitle.includes('today')) {
            dueDate = new Date();
            // Remove 'today' from title? todoist does it only if it looks like a date trigger
            // For now, let's just detect it. Removing from title is tricky without exact match logic.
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
            dueDate
        };
    }
}
