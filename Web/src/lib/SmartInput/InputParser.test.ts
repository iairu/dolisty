// @vitest-environment node
import { describe, it, expect } from 'vitest';
import { InputParser } from './InputParser';

describe('InputParser', () => {
    it('parses simple title', () => {
        const result = InputParser.parse('Buy milk');
        expect(result.title).toBe('Buy milk');
        expect(result.priority).toBeUndefined();
        expect(result.projectId).toBeUndefined();
    });

    it('parses priority (p1)', () => {
        const result = InputParser.parse('Buy milk p1');
        expect(result.title).toBe('Buy milk');
        expect(result.priority).toBe(1); // Mapped to 1 (High)
    });

    it('parses priority (p4)', () => {
        const result = InputParser.parse('p4 Relax');
        expect(result.title).toBe('Relax');
        expect(result.priority).toBe(4);
    });

    it('parses project (#work)', () => {
        const result = InputParser.parse('Meeting #work');
        expect(result.title).toBe('Meeting');
        expect(result.projectId).toBe('work');
    });

    it('parses tags (@urgent)', () => {
        const result = InputParser.parse('Call mom @urgent @family');
        expect(result.title).toBe('Call mom');
        expect(result.tags).toEqual(['urgent', 'family']);
    });

    it('parses simple date (tomorrow)', () => {
        const result = InputParser.parse('Meeting tomorrow');
        expect(result.title).toBe('Meeting');
        expect(result.dueDate).toBeDefined();
        // Check roughly correct date
        const d = new Date();
        d.setDate(d.getDate() + 1);
        expect(result.dueDate?.getDate()).toBe(d.getDate());
    });

    it('parses recurrence (every Friday)', () => {
        const result = InputParser.parse('Gym every Friday');
        expect(result.title).toBe('Gym');
        expect(result.recurrence).toContain('every Friday');
        // Due date matching logic for recurrence is complex, but let's check if it exists
        // If "every Friday" is parsed as a date by Chrono (which we disabled for Recurrence match string logic?)
        // Actually we used Chrono on `title` AFTER removing recurrence.
        // If "every Friday" was removed, Chrono sees "Gym". DueDate = undefined from Chrono.
        // BUT we also run Chrono on `recurrence` string in the code.
        // So `dueDate` should be next Friday.
        expect(result.dueDate).toBeDefined();
    });

    it('parses combined input', () => {
        const result = InputParser.parse('Finish report p1 #work @urgent next monday');
        expect(result.title).toBe('Finish report');
        expect(result.priority).toBe(1);
        expect(result.projectId).toBe('work');
        expect(result.tags).toEqual(['urgent']);
        expect(result.dueDate).toBeDefined();
    });
});
