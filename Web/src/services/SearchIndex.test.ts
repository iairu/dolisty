// @vitest-environment jsdom
import { describe, it, expect, beforeEach } from 'vitest';
import { SearchIndex } from './SearchIndex';
import type { TodoItem } from '../lib/types';

describe('SearchIndex', () => {
    let searchIndex: SearchIndex;

    const mockTasks: TodoItem[] = [
        {
            id: '1',
            title: 'Buy milk',
            isChecked: false,
            priority: 1,
            isRecurring: false,
            kanbanOrder: 0,
            createdDate: new Date(),
            updatedAt: new Date(),
            attachments: []
        },
        {
            id: '2',
            title: 'Walk the dog',
            notes: 'Take him to the park',
            isChecked: false,
            priority: 2,
            isRecurring: false,
            kanbanOrder: 1,
            createdDate: new Date(),
            updatedAt: new Date(),
            attachments: []
        },
        {
            id: '3',
            title: 'Project meeting',
            isChecked: true,
            priority: 1,
            isRecurring: false,
            kanbanOrder: 2,
            createdDate: new Date(),
            updatedAt: new Date(),
            attachments: []
        }
    ];

    beforeEach(() => {
        // Singleton reset is tricky. Ideally verification shouldn't rely on singleton if avoiding side effects.
        // But for this test we can use the instance.
        searchIndex = SearchIndex.getInstance();
        // Clear/rebuild
        // Since we don't have a clear method exposed, we might accumulate.
        // Adding 'build' or 'clear' method would be good for testing.
        // For now, let's just update.
        searchIndex.updateIndex(mockTasks);
    });

    it('indexes tasks and searches by title', () => {
        const results = searchIndex.search('milk');
        expect(results.length).toBe(1);
        expect(results[0].title).toBe('Buy milk');
    });

    it('searches by notes', () => {
        const results = searchIndex.search('park');
        expect(results.length).toBe(1);
        expect(results[0].title).toBe('Walk the dog');
    });

    it('handles fuzzy/partial search', () => {
        // "Project" -> "Proj"
        const results = searchIndex.search('Proj');
        expect(results.length).toBeGreaterThan(0);
        expect(results[0].title).toBe('Project meeting');
    });

    it('returns empty array for empty query', () => {
        const results = searchIndex.search('');
        expect(results).toEqual([]);
    });

    it('does not return duplicate results after multiple updateIndex calls', () => {
        searchIndex.updateIndex(mockTasks);
        searchIndex.updateIndex(mockTasks);

        const results = searchIndex.search('milk');
        const milkMatches = results.filter(r => r.id === '1');
        expect(milkMatches.length).toBe(1);
    });

    it('add() makes a task searchable', () => {
        const newTask: any = {
            id: 'new-99',
            title: 'Completely unique phrase zork',
            isChecked: false, priority: 4, isRecurring: false,
            kanbanOrder: 0, createdDate: new Date(), updatedAt: new Date(), attachments: []
        };
        searchIndex.add(newTask);
        const results = searchIndex.search('zork');
        expect(results.some(r => r.id === 'new-99')).toBe(true);
    });
});
