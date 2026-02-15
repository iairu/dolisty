import FlexSearch from 'flexsearch';
import type { TodoItem } from '../lib/types';

export class SearchIndex {
    private static instance: SearchIndex;
    private index: any; // FlexSearch.Index
    private items: Map<string, TodoItem>;

    private constructor() {
        // @ts-ignore - FlexSearch types can be tricky
        this.index = new FlexSearch.Document({
            document: {
                id: "id",
                index: ["title", "notes", "project"], // Fields to index
                store: true // We might not need store if we look up by ID from external store, but consistent
            },
            tokenize: "forward", // Good for partial matches
            cache: true
        });
        this.items = new Map();
    }

    public static getInstance(): SearchIndex {
        if (!SearchIndex.instance) {
            SearchIndex.instance = new SearchIndex();
        }
        return SearchIndex.instance;
    }

    public add(task: TodoItem): void {
        this.items.set(task.id, task);
        this.index.add({
            id: task.id,
            title: task.title,
            notes: task.notes || "",
            // We need to resolve project name if we want to search by it, 
            // but here we just index what's on the task. 
            // If project is ID, this won't help much unless we pass project name.
            // For now, let's assuming we just index title and notes.
            // Plan said "Index(tasks)".
        });
    }

    public updateIndex(tasks: TodoItem[]): void {
        // FlexSearch doesn't support bulk update easily without clearing or specialized usage.
        // For simplicity and robustness in this scale (avg < 2000 tasks):
        // Re-creating might be expensive. 
        // Better: iterate and add/update. 
        // FlexSearch.add overwrites if ID exists? No, it might duplicate.
        // It's safer to clear and re-add for a full sync, or use update if supported.
        // FlexSearch documentation says .update(id, doc).

        tasks.forEach(task => {
            this.items.set(task.id, task);
            this.index.update({
                id: task.id,
                title: task.title,
                notes: task.notes || ""
            });
        });
    }

    // Full re-index
    public build(tasks: TodoItem[]): void {
        // this.index = ... (reinit) could be faster but messy.
        // Let's rely on update for now, or if we want to be clean:
        tasks.forEach(task => {
            this.add(task); // Add handles add/update in some configs, but .update is safer if existing
        });
    }

    public search(query: string): TodoItem[] {
        if (!query) return [];

        // FlexSearch search returns generic results
        const results = this.index.search(query, {
            limit: 50,
            enrich: true
        });

        // Results structure depends on 'enrich' and 'document' options.
        // With enrich: true, it returns array of objects with 'result' property containing docs?
        // Actually Document index search returns: 
        // [{ field: 'title', result: [doc1, doc2] }, { field: 'notes', result: [...] }]

        // We need to merge them.
        const foundIds = new Set<string>();

        results.forEach((fieldResult: any) => {
            fieldResult.result.forEach((doc: any) => {
                foundIds.add(doc.id); // doc.id or doc (if store is false, it returns ID)
                // If store is true, it returns the doc.
                // We configured store: true.
            });
        });

        // Or simpler: just match IDs to our Map
        const resultTasks: TodoItem[] = [];
        foundIds.forEach(id => {
            const task = this.items.get(id);
            if (task) resultTasks.push(task);
        });

        return resultTasks;
    }
}
