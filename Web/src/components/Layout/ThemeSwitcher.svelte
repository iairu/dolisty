<script lang="ts">
    import { onMount } from 'svelte';
    import { CloudStorage } from '../../services/CloudStorage';

    // Support all theme values: system, light, dark, and custom themes (retro98, retroXP, classic2012, etc.)
    let theme = $state<string>('system');
    let lastLightTheme = $state<string>('light');
    let lastDarkTheme = $state<string>('dark');
    let initialized = $state(false);

    // Light themes: system, light, classic2012, retroXP, retro98, solarized, sepia, pastel
    // Dark themes: dark, nord, dracula, ocean, matrix
    const lightThemes = ['system', 'light', 'classic2012', 'retroXP', 'retro98', 'solarized', 'sepia', 'pastel'];
    const darkThemes = ['dark', 'nord', 'dracula', 'ocean', 'matrix'];

    function isDarkTheme(t: string): boolean {
        return darkThemes.includes(t);
    }

    onMount(async () => {
        // App.svelte already syncs theme on initial load, just read from localStorage
        const stored = CloudStorage.getItem('theme');
        const storedLastLight = CloudStorage.getItem('lastLightTheme');
        const storedLastDark = CloudStorage.getItem('lastDarkTheme');
        
        if (stored) {
            theme = stored;
        }
        if (storedLastLight) {
            lastLightTheme = storedLastLight;
        }
        if (storedLastDark) {
            lastDarkTheme = storedLastDark;
        }
        applyTheme(theme);
        initialized = true;
    });

    $effect(() => {
        // Only apply theme changes after initial mount
        if (initialized) {
            applyTheme(theme);
        }
    });

    function toggleTheme() {
        // Re-read from CloudStorage to get latest values (in case Settings changed them)
        const storedLastLight = CloudStorage.getItem('lastLightTheme');
        const storedLastDark = CloudStorage.getItem('lastDarkTheme');
        if (storedLastLight) lastLightTheme = storedLastLight;
        if (storedLastDark) lastDarkTheme = storedLastDark;
        
        const currentlyDark = isDarkTheme(theme);
        let newTheme: string;
        
        if (currentlyDark) {
            // Switch to last light theme
            newTheme = lastLightTheme;
        } else {
            // Switch to last dark theme
            newTheme = lastDarkTheme;
        }
        
        // Update the last used theme for the category we're switching TO
        if (currentlyDark) {
            // Going from dark to light - save the new light theme
            lastLightTheme = newTheme;
        } else {
            // Going from light to dark - save the new dark theme
            lastDarkTheme = newTheme;
        }
        
        theme = newTheme;
        
        // Persist all values
        CloudStorage.setItem('theme', theme);
        CloudStorage.setItem('lastLightTheme', lastLightTheme);
        CloudStorage.setItem('lastDarkTheme', lastDarkTheme);
        applyTheme(theme);
    }

    function applyTheme(t: string) {
        const root = document.documentElement;
        if (t === 'system') {
            root.removeAttribute('data-theme');
        } else {
            root.setAttribute('data-theme', t);
        }
    }
</script>

<button class="theme-btn" onclick={toggleTheme} title="Toggle Theme: {theme}">
    {#if isDarkTheme(theme)}
        🌙
    {:else}
        ☀️
    {/if}
</button>

<style>
    .theme-btn {
        background: var(--button-bg);
        border: var(--button-border);
        color: var(--button-text);
        font-size: 18px;
        cursor: pointer;
        padding: 0px 8px;
        border-radius: var(--button-radius);
        transition: all 0.2s;
        display: flex;
        align-items: center;
        justify-content: center;
    }
    
    .theme-btn:hover {
        opacity: 0.9;
    }

    :root[data-theme="retro98"] .theme-btn:active {
        border: var(--border-inset);
    }
</style>
