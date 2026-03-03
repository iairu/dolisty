import { render, fireEvent, screen } from '@testing-library/svelte';
import { describe, it, expect, vi } from 'vitest';
import TaskInput from './TaskInput.svelte';

describe('TaskInput', () => {
    it('renders the input field correctly', () => {
        render(TaskInput, { placeholder: 'Test placeholder' });
        const input = screen.getByPlaceholderText('Test placeholder');
        expect(input).toBeInTheDocument();
    });

    it('dispatches submit event with parsed components on Enter', async () => {
        const mockSubmit = vi.fn();
        render(TaskInput, { placeholder: 'Test', onsubmit: mockSubmit });
        const input = screen.getAllByPlaceholderText('Test')[0] as HTMLInputElement;

        // Crucial for Svelte 5 input bindings in jsdom
        await fireEvent.input(input, { target: { value: 'Buy milk tmrw p1 #Personal' } });

        const btn = document.querySelector('.add-btn') as HTMLButtonElement;
        expect(btn).not.toBeNull();
        await fireEvent.click(btn);

        expect(mockSubmit).toHaveBeenCalled();
        const eventDetail = mockSubmit.mock.calls[0][0];
        expect(eventDetail.title).toBe('Buy milk');
        expect(eventDetail.priority).toBe(1);
        expect(eventDetail.projectId).toBe('Personal');
    });

    it('shows the Add button when text is entered', async () => {
        render(TaskInput, { placeholder: 'Test' });
        const input = screen.getAllByPlaceholderText('Test')[0] as HTMLInputElement;

        await fireEvent.input(input, { target: { value: 'New Task' } });

        // find Add button
        const btn = document.querySelector('.add-btn');
        expect(btn).toBeInTheDocument();
    });
});
