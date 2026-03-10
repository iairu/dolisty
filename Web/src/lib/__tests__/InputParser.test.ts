import { describe, it, expect, vi, beforeEach } from 'vitest';
import { InputParser } from '../SmartInput/InputParser';

// chrono-node uses Date.now() internally — freeze time for determinism
const FIXED_DATE = new Date('2024-03-15T12:00:00.000Z');
beforeEach(() => {
    vi.setSystemTime(FIXED_DATE);
});

describe('InputParser.parse()', () => {
    describe('Priority parsing', () => {
        it('extracts p1 priority', () => {
            const result = InputParser.parse('Buy milk p1');
            expect(result.priority).toBe(1);
            expect(result.title).toBe('Buy milk');
        });

        it('extracts p2 priority case-insensitive', () => {
            const result = InputParser.parse('Fix bug P2');
            expect(result.priority).toBe(2);
            expect(result.title).toBe('Fix bug');
        });

        it('extracts p4 priority', () => {
            const result = InputParser.parse('p4 Optional task');
            expect(result.priority).toBe(4);
            expect(result.title).toBe('Optional task');
        });

        it('returns undefined priority when no priority specified', () => {
            const result = InputParser.parse('Buy milk');
            expect(result.priority).toBeUndefined();
        });
    });

    describe('Project parsing', () => {
        it('extracts #project from end of string', () => {
            const result = InputParser.parse('Buy milk #Groceries');
            expect(result.projectId).toBe('Groceries');
            expect(result.title).toBe('Buy milk');
        });

        it('extracts #project from middle of string', () => {
            const result = InputParser.parse('Fix #Work bug report');
            expect(result.projectId).toBe('Work');
        });

        it('handles hyphenated project names', () => {
            const result = InputParser.parse('Task #my-project');
            expect(result.projectId).toBe('my-project');
        });

        it('returns undefined projectId when no project', () => {
            const result = InputParser.parse('Just a plain task');
            expect(result.projectId).toBeUndefined();
        });
    });

    describe('Tag parsing', () => {
        it('extracts single @tag', () => {
            const result = InputParser.parse('Buy milk @shopping');
            expect(result.tags).toContain('shopping');
            expect(result.title).toBe('Buy milk');
        });

        it('extracts multiple @tags', () => {
            const result = InputParser.parse('Task @urgent @home @errands');
            expect(result.tags).toHaveLength(3);
            expect(result.tags).toContain('urgent');
            expect(result.tags).toContain('home');
            expect(result.tags).toContain('errands');
        });

        it('returns undefined tags when none present', () => {
            const result = InputParser.parse('Plain task');
            expect(result.tags).toBeUndefined();
        });
    });

    describe('Recurrence parsing', () => {
        it('recognizes "daily" recurrence', () => {
            const result = InputParser.parse('Morning standup daily');
            expect(result.isRecurring).toBe(true);
            expect(result.recurrenceRule?.frequency).toBe('daily');
        });

        it('recognizes "weekly" recurrence', () => {
            const result = InputParser.parse('Report weekly');
            expect(result.isRecurring).toBe(true);
            expect(result.recurrenceRule?.frequency).toBe('weekly');
        });

        it('recognizes "every Monday" pattern', () => {
            const result = InputParser.parse('Team meeting every Monday');
            expect(result.isRecurring).toBe(true);
            expect(result.recurrenceRule).toBeDefined();
        });
    });

    describe('Natural language date parsing', () => {
        it('parses "tomorrow" into due date', () => {
            const result = InputParser.parse('Doctor appointment tomorrow');
            expect(result.dueDate).toBeDefined();
            if (result.dueDate) {
                const tomorrow = new Date(FIXED_DATE);
                tomorrow.setDate(tomorrow.getDate() + 1);
                expect(result.dueDate.getDate()).toBe(tomorrow.getDate());
            }
        });
    });

    describe('Combined parsing', () => {
        it('handles all attributes at once', () => {
            const result = InputParser.parse('Fix bug p2 #Work @urgent tomorrow');
            expect(result.priority).toBe(2);
            expect(result.projectId).toBe('Work');
            expect(result.tags).toContain('urgent');
            expect(result.dueDate).toBeDefined();
            expect(result.title.toLowerCase()).toContain('fix bug');
        });

        it('preserves title text correctly after extraction', () => {
            const result = InputParser.parse('Buy groceries p3 #Personal @shopping');
            expect(result.title).toBe('Buy groceries');
        });

        it('returns empty title for input that is only metadata', () => {
            // Edge case: all tokens are removed
            const result = InputParser.parse('p1 @tag');
            expect(result.title.trim()).toBe('');
        });
    });

    describe('Edge cases', () => {
        it('handles empty string', () => {
            const result = InputParser.parse('');
            expect(result.title).toBe('');
            expect(result.priority).toBeUndefined();
            expect(result.tags).toBeUndefined();
        });

        it('handles string with only spaces', () => {
            const result = InputParser.parse('   ');
            expect(result.title.trim()).toBe('');
        });

        it('does not extract p5 as priority', () => {
            const result = InputParser.parse('Task p5');
            expect(result.priority).toBeUndefined();
            expect(result.title).toBe('Task p5');
        });
    });
});
