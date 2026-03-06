import { describe, it, expect, beforeEach, afterEach, vi } from 'vitest';
import { render, cleanup, fireEvent } from '@testing-library/svelte';
import Sidebar from './Sidebar.svelte';

// Mock CloudStorage and Adapter
vi.mock('../../services/CloudStorage', () => ({
    CloudStorage: {
        getItem: vi.fn(),
        setItem: vi.fn(),
        syncKey: vi.fn(),
    },
}));

vi.mock('../../services/Adapter', () => ({
    activeAdapter: {
        getTasks: vi.fn().mockResolvedValue([]),
        getProjects: vi.fn().mockResolvedValue([]),
        getProjectGroups: vi.fn().mockResolvedValue([]),
        getSections: vi.fn().mockResolvedValue([]),
        saveTask: vi.fn().mockResolvedValue(undefined),
        saveProject: vi.fn().mockResolvedValue(undefined),
        saveProjectGroup: vi.fn().mockResolvedValue(undefined),
        saveSection: vi.fn().mockResolvedValue(undefined),
        deleteTask: vi.fn().mockResolvedValue(undefined),
        deleteProject: vi.fn().mockResolvedValue(undefined),
        deleteProjectGroup: vi.fn().mockResolvedValue(undefined),
        deleteSection: vi.fn().mockResolvedValue(undefined),
        getCloudValue: vi.fn().mockResolvedValue(null),
        setCloudValue: vi.fn().mockResolvedValue(undefined),
        logAction: vi.fn().mockResolvedValue(undefined),
        getActionLogs: vi.fn().mockResolvedValue([]),
    },
}));

describe('Sidebar', () => {
    beforeEach(() => {
        vi.clearAllMocks();
        document.documentElement.removeAttribute('data-theme');
        localStorage.clear();
    });

    afterEach(() => {
        cleanup();
    });

    it('should highlight inbox by default when no activeProjectId', async () => {
        const { getByText } = render(Sidebar, {
            props: {
                projects: [],
                projectGroups: [],
                tasks: [],
                activeProjectId: null,
                showKarmaView: false,
                isSettingsOpen: false,
                isOpen: true,
            },
        });

        await new Promise(resolve => setTimeout(resolve, 10));

        const inboxItem = getByText('Inbox').closest('li');
        expect(inboxItem).toHaveClass('active');
    });

    it('should highlight today when activeProjectId is today', async () => {
        const { getByText } = render(Sidebar, {
            props: {
                projects: [],
                projectGroups: [],
                tasks: [],
                activeProjectId: 'today',
                showKarmaView: false,
                isSettingsOpen: false,
                isOpen: true,
            },
        });

        await new Promise(resolve => setTimeout(resolve, 10));

        const todayItem = getByText('Today').closest('li');
        expect(todayItem).toHaveClass('active');
    });

    it('should highlight upcoming when activeProjectId is upcoming', async () => {
        const { getByText } = render(Sidebar, {
            props: {
                projects: [],
                projectGroups: [],
                tasks: [],
                activeProjectId: 'upcoming',
                showKarmaView: false,
                isSettingsOpen: false,
                isOpen: true,
            },
        });

        await new Promise(resolve => setTimeout(resolve, 10));

        const upcomingItem = getByText('Upcoming').closest('li');
        expect(upcomingItem).toHaveClass('active');
    });

    it('should highlight karma button when showKarmaView is true', async () => {
        const { getByText } = render(Sidebar, {
            props: {
                projects: [],
                projectGroups: [],
                tasks: [],
                activeProjectId: 'inbox', // Still on inbox
                showKarmaView: true, // But showing karma view
                isSettingsOpen: false,
                isOpen: true,
            },
        });

        await new Promise(resolve => setTimeout(resolve, 10));

        const karmaButton = getByText('✨ Karma & Activity').closest('button');
        expect(karmaButton).toHaveClass('active');
    });

    it('should highlight settings button when isSettingsOpen is true', async () => {
        const { getByText } = render(Sidebar, {
            props: {
                projects: [],
                projectGroups: [],
                tasks: [],
                activeProjectId: 'inbox',
                showKarmaView: false,
                isSettingsOpen: true,
                isOpen: true,
            },
        });

        await new Promise(resolve => setTimeout(resolve, 10));

        const settingsButton = getByText('⚙️ Settings').closest('button');
        expect(settingsButton).toHaveClass('active');
    });

    it('INTEGRATION: should unhighlight inbox and highlight karma when navigating to karma page', async () => {
        // Step 1: Start on inbox page
        const { rerender } = render(Sidebar, {
            props: {
                projects: [],
                projectGroups: [],
                tasks: [],
                activeProjectId: 'inbox',
                showKarmaView: false,
                isSettingsOpen: false,
                isOpen: true,
            },
        });

        await new Promise(resolve => setTimeout(resolve, 10));

        // Verify inbox is highlighted
        const inboxItem = document.querySelector('li[role="button"]:has(.label:contains("Inbox"))') || 
                          Array.from(document.querySelectorAll('li')).find(li => li.textContent?.includes('Inbox'));
        expect(inboxItem).toHaveClass('active');

        // Step 2: Navigate to karma page
        rerender({
            projects: [],
            projectGroups: [],
            tasks: [],
            activeProjectId: 'inbox', // activeProjectId stays the same
            showKarmaView: true, // But showKarmaView becomes true
            isSettingsOpen: false,
            isOpen: true,
        });

        await new Promise(resolve => setTimeout(resolve, 10));

        // Verify inbox is NO LONGER highlighted
        expect(inboxItem).not.toHaveClass('active');

        // Verify karma button IS highlighted
        const karmaButton = document.querySelector('button.settings-btn:has(span:contains("✨ Karma & Activity"))') ||
                           Array.from(document.querySelectorAll('button.settings-btn')).find(btn => btn.textContent?.includes('Karma'));
        expect(karmaButton).toHaveClass('active');
    });

    it('INTEGRATION: should unhighlight karma and highlight inbox when navigating back from karma page', async () => {
        // Step 1: Start on karma page
        const { rerender } = render(Sidebar, {
            props: {
                projects: [],
                projectGroups: [],
                tasks: [],
                activeProjectId: 'inbox',
                showKarmaView: true,
                isSettingsOpen: false,
                isOpen: true,
            },
        });

        await new Promise(resolve => setTimeout(resolve, 10));

        // Verify karma button is highlighted
        const karmaButton = Array.from(document.querySelectorAll('button.settings-btn')).find(btn => 
            btn.textContent?.includes('Karma')
        );
        expect(karmaButton).toHaveClass('active');

        // Verify inbox is NOT highlighted
        const inboxItem = Array.from(document.querySelectorAll('li')).find(li => 
            li.textContent?.includes('Inbox')
        );
        expect(inboxItem).not.toHaveClass('active');

        // Step 2: Navigate back to inbox
        rerender({
            projects: [],
            projectGroups: [],
            tasks: [],
            activeProjectId: 'inbox',
            showKarmaView: false, // showKarmaView becomes false
            isSettingsOpen: false,
            isOpen: true,
        });

        await new Promise(resolve => setTimeout(resolve, 10));

        // Verify karma button is NO LONGER highlighted
        expect(karmaButton).not.toHaveClass('active');

        // Verify inbox IS highlighted
        expect(inboxItem).toHaveClass('active');
    });

    it('should handle full navigation cycle: inbox -> karma -> inbox -> today -> karma', async () => {
        const { rerender } = render(Sidebar, {
            props: {
                projects: [],
                projectGroups: [],
                tasks: [],
                activeProjectId: 'inbox',
                showKarmaView: false,
                isSettingsOpen: false,
                isOpen: true,
            },
        });

        await new Promise(resolve => setTimeout(resolve, 10));

        // Helper to get elements
        const getInbox = () => Array.from(document.querySelectorAll('li')).find(li => li.textContent?.includes('Inbox'));
        const getToday = () => Array.from(document.querySelectorAll('li')).find(li => li.textContent?.includes('Today'));
        const getKarma = () => Array.from(document.querySelectorAll('button.settings-btn')).find(btn => btn.textContent?.includes('Karma'));

        // 1. Inbox active
        expect(getInbox()).toHaveClass('active');
        expect(getKarma()).not.toHaveClass('active');

        // 2. Navigate to karma
        rerender({
            projects: [],
            projectGroups: [],
            tasks: [],
            activeProjectId: 'inbox',
            showKarmaView: true,
            isSettingsOpen: false,
            isOpen: true,
        });
        await new Promise(resolve => setTimeout(resolve, 10));
        expect(getInbox()).not.toHaveClass('active');
        expect(getKarma()).toHaveClass('active');

        // 3. Navigate back to inbox
        rerender({
            projects: [],
            projectGroups: [],
            tasks: [],
            activeProjectId: 'inbox',
            showKarmaView: false,
            isSettingsOpen: false,
            isOpen: true,
        });
        await new Promise(resolve => setTimeout(resolve, 10));
        expect(getInbox()).toHaveClass('active');
        expect(getKarma()).not.toHaveClass('active');

        // 4. Navigate to today
        rerender({
            projects: [],
            projectGroups: [],
            tasks: [],
            activeProjectId: 'today',
            showKarmaView: false,
            isSettingsOpen: false,
            isOpen: true,
        });
        await new Promise(resolve => setTimeout(resolve, 10));
        expect(getInbox()).not.toHaveClass('active');
        expect(getToday()).toHaveClass('active');
        expect(getKarma()).not.toHaveClass('active');

        // 5. Navigate to karma from today
        rerender({
            projects: [],
            projectGroups: [],
            tasks: [],
            activeProjectId: 'today',
            showKarmaView: true,
            isSettingsOpen: false,
            isOpen: true,
        });
        await new Promise(resolve => setTimeout(resolve, 10));
        expect(getInbox()).not.toHaveClass('active');
        expect(getToday()).not.toHaveClass('active');
        expect(getKarma()).toHaveClass('active');
    });
});
