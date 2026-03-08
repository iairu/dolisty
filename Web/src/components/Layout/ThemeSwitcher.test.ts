import { describe, it, expect, beforeEach, afterEach, vi } from 'vitest';
import { render, cleanup, fireEvent } from '@testing-library/svelte';
import ThemeSwitcher from './ThemeSwitcher.svelte';

describe('ThemeSwitcher', () => {
    beforeEach(() => {
        vi.clearAllMocks();
        document.documentElement.removeAttribute('data-theme');
        localStorage.clear();
    });

    afterEach(() => {
        cleanup();
    });

    it('should default to system theme when no stored theme exists', async () => {
        localStorage.clear();

        render(ThemeSwitcher);
        await new Promise(resolve => setTimeout(resolve, 10));

        expect(document.documentElement.getAttribute('data-theme')).toBeNull();
    });

    it('should restore light theme from localStorage', async () => {
        localStorage.setItem('theme', 'light');

        render(ThemeSwitcher);
        await new Promise(resolve => setTimeout(resolve, 10));

        expect(document.documentElement.getAttribute('data-theme')).toBe('light');
    });

    it('should restore dark theme from localStorage', async () => {
        localStorage.setItem('theme', 'dark');

        render(ThemeSwitcher);
        await new Promise(resolve => setTimeout(resolve, 10));

        expect(document.documentElement.getAttribute('data-theme')).toBe('dark');
    });

    it('should restore custom theme (win98) from localStorage', async () => {
        localStorage.setItem('theme', 'win98');

        render(ThemeSwitcher);
        await new Promise(resolve => setTimeout(resolve, 10));

        expect(document.documentElement.getAttribute('data-theme')).toBe('win98');
    });

    it('should restore custom theme (winxp) from localStorage', async () => {
        localStorage.setItem('theme', 'winxp');

        render(ThemeSwitcher);
        await new Promise(resolve => setTimeout(resolve, 10));

        expect(document.documentElement.getAttribute('data-theme')).toBe('winxp');
    });

    it('should restore custom theme (fb2012) from localStorage', async () => {
        localStorage.setItem('theme', 'fb2012');

        render(ThemeSwitcher);
        await new Promise(resolve => setTimeout(resolve, 10));

        expect(document.documentElement.getAttribute('data-theme')).toBe('fb2012');
    });

    it('INTEGRATION: should persist retro98 theme through karma page navigation (full scenario)', async () => {
        // This test simulates the exact user flow:
        // 1. User sets theme to Retro 98
        // 2. User navigates to karma page (ThemeSwitcher unmounts)
        // 3. User navigates back to inbox (ThemeSwitcher remounts)
        // 4. Theme should still be Retro 98

        // Step 1: Initial state - theme is set to retro98
        localStorage.setItem('theme', 'retro98');
        localStorage.setItem('lastLightTheme', 'retro98');
        localStorage.setItem('lastDarkTheme', 'dark');

        // Render on inbox page
        const { unmount: unmountInbox } = render(ThemeSwitcher);
        await new Promise(resolve => setTimeout(resolve, 10));

        // Verify theme is applied on inbox
        expect(document.documentElement.getAttribute('data-theme')).toBe('retro98');

        // Step 2: Navigate to karma page (unmount ThemeSwitcher)
        unmountInbox();

        // Simulate time passing on karma page (no ThemeSwitcher rendered)
        await new Promise(resolve => setTimeout(resolve, 50));

        // Step 3: Navigate back to inbox (remount ThemeSwitcher)
        // localStorage should still have 'retro98'

        render(ThemeSwitcher);
        await new Promise(resolve => setTimeout(resolve, 10));

        // Step 4: Verify theme is restored to retro98 (NOT defaulting to system/light)
        expect(document.documentElement.getAttribute('data-theme')).toBe('retro98');
    });

    it('INTEGRATION: should persist retro98 theme through settings navigation and refresh', async () => {
        // This test simulates the bug scenario:
        // 1. User is on inbox with retro98 theme
        // 2. User opens settings (ThemeSwitcher may unmount)
        // 3. SettingsView reads theme from localStorage
        // 4. User closes settings or refreshes page
        // 5. Theme should still be retro98

        // Step 1: Initial state - theme is retro98
        localStorage.setItem('theme', 'retro98');
        localStorage.setItem('lastLightTheme', 'retro98');
        localStorage.setItem('lastDarkTheme', 'dark');

        // Render ThemeSwitcher on inbox
        const { unmount: unmountInbox } = render(ThemeSwitcher);
        await new Promise(resolve => setTimeout(resolve, 10));

        // Verify theme is applied
        expect(document.documentElement.getAttribute('data-theme')).toBe('retro98');

        // Step 2: Open settings (unmount ThemeSwitcher)
        unmountInbox();

        // Step 3: Simulate page refresh (new mount of ThemeSwitcher)
        // localStorage should still have the theme

        render(ThemeSwitcher);
        await new Promise(resolve => setTimeout(resolve, 10));

        // Step 4: Verify theme is still retro98 after "refresh"
        expect(document.documentElement.getAttribute('data-theme')).toBe('retro98');
    });

    it('should toggle theme between last light and last dark themes', async () => {
        // Mock initial state: system (light theme) with last dark theme set to nord
        localStorage.setItem('theme', 'system');
        localStorage.setItem('lastLightTheme', 'light');
        localStorage.setItem('lastDarkTheme', 'nord');

        const { getByRole } = render(ThemeSwitcher);
        const button = getByRole('button');
        await new Promise(resolve => setTimeout(resolve, 10));

        // Initial state: system (light theme)
        expect(document.documentElement.getAttribute('data-theme')).toBeNull();

        // Toggle to last dark theme (nord)
        await fireEvent.click(button);
        await new Promise(resolve => setTimeout(resolve, 10));
        expect(document.documentElement.getAttribute('data-theme')).toBe('nord');

        // Toggle back to last light theme (light - the stored last light theme)
        await fireEvent.click(button);
        await new Promise(resolve => setTimeout(resolve, 10));
        expect(document.documentElement.getAttribute('data-theme')).toBe('light');

        // Toggle to dark again (nord - the stored last dark theme)
        await fireEvent.click(button);
        await new Promise(resolve => setTimeout(resolve, 10));
        expect(document.documentElement.getAttribute('data-theme')).toBe('nord');
    });

    it('should save theme and last used themes to localStorage when toggled', async () => {
        // Mock initial state: system (light theme) with last dark theme set to nord
        localStorage.setItem('theme', 'system');
        localStorage.setItem('lastLightTheme', 'light');
        localStorage.setItem('lastDarkTheme', 'nord');

        const { getByRole } = render(ThemeSwitcher);
        const button = getByRole('button');
        await new Promise(resolve => setTimeout(resolve, 10));

        // Toggle from system (light) to nord (dark)
        await fireEvent.click(button);
        await new Promise(resolve => setTimeout(resolve, 10));

        // Verify theme is saved and lastDarkTheme is updated to the new dark theme
        expect(localStorage.getItem('theme')).toBe('nord');
        expect(localStorage.getItem('lastLightTheme')).toBe('light');
        expect(localStorage.getItem('lastDarkTheme')).toBe('nord');
    });

    it('should use updated dark theme from Settings without refresh', async () => {
        // Simulate: User changes dark theme preference in Settings from nord to dracula
        localStorage.setItem('theme', 'system');
        localStorage.setItem('lastLightTheme', 'light');
        localStorage.setItem('lastDarkTheme', 'nord');

        const { getByRole } = render(ThemeSwitcher);
        const button = getByRole('button');
        await new Promise(resolve => setTimeout(resolve, 10));

        // Initial toggle: system -> nord
        await fireEvent.click(button);
        await new Promise(resolve => setTimeout(resolve, 10));
        expect(document.documentElement.getAttribute('data-theme')).toBe('nord');

        // Simulate Settings changing lastDarkTheme to dracula
        localStorage.setItem('lastDarkTheme', 'dracula');

        // Toggle back to light
        await fireEvent.click(button);
        await new Promise(resolve => setTimeout(resolve, 10));
        expect(document.documentElement.getAttribute('data-theme')).toBe('light');

        // Toggle to dark again - should use the NEW dark theme (dracula) without refresh
        await fireEvent.click(button);
        await new Promise(resolve => setTimeout(resolve, 10));
        expect(document.documentElement.getAttribute('data-theme')).toBe('dracula');
    });
});
