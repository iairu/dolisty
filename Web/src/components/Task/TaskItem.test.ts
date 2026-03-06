import { describe, it, expect, beforeEach, afterEach } from 'vitest';
import { render } from '@testing-library/svelte';
import TaskItem from './TaskItem.svelte';
import type { TodoItem } from '../../lib/types';

describe('TaskItem - Theme Compatibility', () => {
    const mockTask: TodoItem = {
        id: 'test-1',
        title: 'Test Task',
        isChecked: false,
        priority: 1,
        isRecurring: false,
        kanbanOrder: 0,
        createdDate: new Date(),
        attachments: [],
        updatedAt: new Date(),
        hlc_timestamp: 'test'
    };

    const completedTask: TodoItem = {
        ...mockTask,
        isChecked: true
    };

    beforeEach(() => {
        document.documentElement.removeAttribute('data-theme');
        document.body.innerHTML = '';
    });

    afterEach(() => {
        document.body.innerHTML = '';
    });

    const themes = ['default', 'dark', 'win98', 'winxp', 'fb2012', 'nord', 'dracula', 'solarized', 'ocean', 'sepia'];

    themes.forEach(theme => {
        it(`should display priority 1 color on checkbox for ${theme} theme`, async () => {
            if (theme !== 'default') {
                document.documentElement.setAttribute('data-theme', theme);
            }

            const { container } = render(TaskItem, {
                props: {
                    task: mockTask,
                    projectName: 'Test Project'
                }
            });

            await new Promise(resolve => setTimeout(resolve, 10));

            const checkbox = container.querySelector('.checkbox');
            expect(checkbox).toBeTruthy();

            // Check that priority color is applied via inline style
            const style = checkbox!.getAttribute('style');
            expect(style).toContain('--priority-color');
            expect(style).toContain('--priority-bg');
        });

        it(`should display completed task as checked for ${theme} theme`, async () => {
            if (theme !== 'default') {
                document.documentElement.setAttribute('data-theme', theme);
            }

            const { container } = render(TaskItem, {
                props: {
                    task: completedTask,
                    projectName: 'Test Project'
                }
            });

            await new Promise(resolve => setTimeout(resolve, 10));

            const checkbox = container.querySelector('.checkbox');
            const title = container.querySelector('.title');

            expect(checkbox).toBeTruthy();
            expect(title).toBeTruthy();

            // Check checkbox has checked class
            expect(checkbox).toHaveClass('checked');

            // Check title has checked class (strikethrough is applied via CSS class)
            expect(title).toHaveClass('checked');
        });

        it(`should display priority colors correctly for all priorities in ${theme} theme`, async () => {
            if (theme !== 'default') {
                document.documentElement.setAttribute('data-theme', theme);
            }

            const priorities = [
                { priority: 1, name: 'P1' },
                { priority: 2, name: 'P2' },
                { priority: 3, name: 'P3' },
                { priority: 4, name: 'P4' }
            ];

            for (const { priority, name } of priorities) {
                const task: TodoItem = {
                    ...mockTask,
                    priority,
                    title: `Task ${name}`
                };

                const { container } = render(TaskItem, {
                    props: {
                        task,
                        projectName: 'Test Project'
                    }
                });

                await new Promise(resolve => setTimeout(resolve, 10));

                const checkbox = container.querySelector('.checkbox');
                expect(checkbox).toBeTruthy();

                const style = checkbox!.getAttribute('style');
                expect(style).toContain('--priority-color');

                document.body.innerHTML = ''; // Clear for next iteration
            }
        });
    });

    it('INTEGRATION: should properly style tasks across all themes (priority + completion)', async () => {
        // This test verifies both issues are fixed across all themes
        
        const testCases = [
            { theme: 'default', expectedPriorityColor: true, expectedCheckedVisibility: true },
            { theme: 'win98', expectedPriorityColor: true, expectedCheckedVisibility: true },
            { theme: 'winxp', expectedPriorityColor: true, expectedCheckedVisibility: true },
            { theme: 'fb2012', expectedPriorityColor: true, expectedCheckedVisibility: true },
            { theme: 'nord', expectedPriorityColor: true, expectedCheckedVisibility: true },
            { theme: 'dracula', expectedPriorityColor: true, expectedCheckedVisibility: true },
        ];

        for (const { theme, expectedPriorityColor, expectedCheckedVisibility } of testCases) {
            // Setup theme
            if (theme !== 'default') {
                document.documentElement.setAttribute('data-theme', theme);
            } else {
                document.documentElement.removeAttribute('data-theme');
            }

            // Test 1: Priority color on unchecked task
            const { container: container1 } = render(TaskItem, {
                props: { task: mockTask, projectName: 'Test' }
            });
            await new Promise(resolve => setTimeout(resolve, 10));

            const checkbox1 = container1.querySelector('.checkbox');
            expect(checkbox1, `${theme}: checkbox should exist`).toBeTruthy();
            
            if (expectedPriorityColor) {
                const style = checkbox1!.getAttribute('style');
                expect(style, `${theme}: should have priority color`).toContain('--priority-color');
            }

            document.body.innerHTML = '';

            // Test 2: Completed task visibility
            const { container: container2 } = render(TaskItem, {
                props: { task: completedTask, projectName: 'Test' }
            });
            await new Promise(resolve => setTimeout(resolve, 10));

            const checkbox2 = container2.querySelector('.checkbox');
            const title2 = container2.querySelector('.title');

            expect(checkbox2, `${theme}: completed checkbox should exist`).toBeTruthy();
            expect(title2, `${theme}: completed title should exist`).toBeTruthy();

            if (expectedCheckedVisibility) {
                expect(checkbox2).toHaveClass('checked');
                expect(title2).toHaveClass('checked');
            }

            document.body.innerHTML = '';
        }
    });
});
