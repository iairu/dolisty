import { describe, it, expect, beforeEach, afterEach, vi } from 'vitest';
import { render, cleanup, fireEvent } from '@testing-library/svelte';
import ThemeSwitcher from './ThemeSwitcher.svelte';

// Mock CloudStorage
vi.mock('../../services/CloudStorage', () => ({
    CloudStorage: {
        getItem: vi.fn(),
        setItem: vi.fn(),
        syncKey: vi.fn(),
    },
}));

import { CloudStorage } from '../../services/CloudStorage';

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
        vi.mocked(CloudStorage.getItem).mockReturnValue(null);
        
        render(ThemeSwitcher);
        await new Promise(resolve => setTimeout(resolve, 10));
        
        expect(document.documentElement.getAttribute('data-theme')).toBeNull();
    });

    it('should restore light theme from localStorage', async () => {
        vi.mocked(CloudStorage.getItem).mockReturnValue('light');
        
        render(ThemeSwitcher);
        await new Promise(resolve => setTimeout(resolve, 10));
        
        expect(document.documentElement.getAttribute('data-theme')).toBe('light');
    });

    it('should restore dark theme from localStorage', async () => {
        vi.mocked(CloudStorage.getItem).mockReturnValue('dark');
        
        render(ThemeSwitcher);
        await new Promise(resolve => setTimeout(resolve, 10));
        
        expect(document.documentElement.getAttribute('data-theme')).toBe('dark');
    });

    it('should restore custom theme (win98) from localStorage', async () => {
        vi.mocked(CloudStorage.getItem).mockReturnValue('win98');
        
        render(ThemeSwitcher);
        await new Promise(resolve => setTimeout(resolve, 10));
        
        expect(document.documentElement.getAttribute('data-theme')).toBe('win98');
    });

    it('should restore custom theme (winxp) from localStorage', async () => {
        vi.mocked(CloudStorage.getItem).mockReturnValue('winxp');
        
        render(ThemeSwitcher);
        await new Promise(resolve => setTimeout(resolve, 10));
        
        expect(document.documentElement.getAttribute('data-theme')).toBe('winxp');
    });

    it('should restore custom theme (fb2012) from localStorage', async () => {
        vi.mocked(CloudStorage.getItem).mockReturnValue('fb2012');
        
        render(ThemeSwitcher);
        await new Promise(resolve => setTimeout(resolve, 10));
        
        expect(document.documentElement.getAttribute('data-theme')).toBe('fb2012');
    });

    it('INTEGRATION: should persist win98 theme through karma page navigation (full scenario)', async () => {
        // This test simulates the exact user flow:
        // 1. User sets theme to Windows 98
        // 2. User navigates to karma page (ThemeSwitcher unmounts)
        // 3. User navigates back to inbox (ThemeSwitcher remounts)
        // 4. Theme should still be Windows 98
        
        // Step 1: Initial state - theme is set to win98
        vi.mocked(CloudStorage.getItem).mockReturnValue('win98');
        vi.mocked(CloudStorage.setItem).mockResolvedValue(undefined);
        
        // Render on inbox page
        const { unmount: unmountInbox } = render(ThemeSwitcher);
        await new Promise(resolve => setTimeout(resolve, 10));
        
        // Verify theme is applied on inbox
        expect(document.documentElement.getAttribute('data-theme')).toBe('win98');
        
        // Step 2: Navigate to karma page (unmount ThemeSwitcher)
        unmountInbox();
        
        // Simulate time passing on karma page (no ThemeSwitcher rendered)
        await new Promise(resolve => setTimeout(resolve, 50));
        
        // Step 3: Navigate back to inbox (remount ThemeSwitcher)
        // localStorage should still have 'win98'
        vi.mocked(CloudStorage.getItem).mockReturnValue('win98');
        
        render(ThemeSwitcher);
        await new Promise(resolve => setTimeout(resolve, 10));
        
        // Step 4: Verify theme is restored to win98 (NOT defaulting to system/light)
        expect(document.documentElement.getAttribute('data-theme')).toBe('win98');
    });

    it('INTEGRATION: should persist win98 theme through settings navigation and refresh', async () => {
        // This test simulates the bug scenario:
        // 1. User is on inbox with win98 theme
        // 2. User opens settings (ThemeSwitcher may unmount)
        // 3. SettingsView reads theme from CloudStorage
        // 4. User closes settings or refreshes page
        // 5. Theme should still be win98
        
        // Step 1: Initial state - theme is win98
        vi.mocked(CloudStorage.getItem).mockReturnValue('win98');
        vi.mocked(CloudStorage.setItem).mockResolvedValue(undefined);
        vi.mocked(CloudStorage.syncKey).mockResolvedValue(undefined);
        
        // Render ThemeSwitcher on inbox
        const { unmount: unmountInbox } = render(ThemeSwitcher);
        await new Promise(resolve => setTimeout(resolve, 10));
        
        // Verify theme is applied
        expect(document.documentElement.getAttribute('data-theme')).toBe('win98');
        
        // Step 2: Open settings (unmount ThemeSwitcher)
        unmountInbox();
        
        // Simulate SettingsView mounting and syncing theme
        // SettingsView calls CloudStorage.syncKey('theme') then CloudStorage.getItem('theme')
        expect(CloudStorage.syncKey).not.toHaveBeenCalled(); // Not called yet
        
        // Step 3: Simulate page refresh (new mount of ThemeSwitcher)
        // CloudStorage.syncKey is called by App.svelte onMount
        vi.mocked(CloudStorage.getItem).mockReturnValue('win98');
        
        render(ThemeSwitcher);
        await new Promise(resolve => setTimeout(resolve, 10));
        
        // Step 4: Verify theme is still win98 after "refresh"
        expect(document.documentElement.getAttribute('data-theme')).toBe('win98');
    });

    it('should toggle theme from system to light to dark and back', async () => {
        vi.mocked(CloudStorage.getItem).mockReturnValue('system');
        
        const { getByRole } = render(ThemeSwitcher);
        const button = getByRole('button');
        await new Promise(resolve => setTimeout(resolve, 10));
        
        // Initial state: system
        expect(document.documentElement.getAttribute('data-theme')).toBeNull();
        
        // Toggle to light
        await fireEvent.click(button);
        await new Promise(resolve => setTimeout(resolve, 10));
        expect(document.documentElement.getAttribute('data-theme')).toBe('light');
        
        // Toggle to dark
        await fireEvent.click(button);
        await new Promise(resolve => setTimeout(resolve, 10));
        expect(document.documentElement.getAttribute('data-theme')).toBe('dark');
        
        // Toggle back to system
        await fireEvent.click(button);
        await new Promise(resolve => setTimeout(resolve, 10));
        expect(document.documentElement.getAttribute('data-theme')).toBeNull();
    });

    it('should save theme to CloudStorage when toggled', async () => {
        vi.mocked(CloudStorage.getItem).mockReturnValue('system');
        vi.mocked(CloudStorage.setItem).mockResolvedValue(undefined);
        
        const { getByRole } = render(ThemeSwitcher);
        const button = getByRole('button');
        await new Promise(resolve => setTimeout(resolve, 10));
        
        await fireEvent.click(button);
        await new Promise(resolve => setTimeout(resolve, 10));
        
        expect(CloudStorage.setItem).toHaveBeenCalledWith('theme', 'light');
    });
});
