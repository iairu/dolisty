<script lang="ts">
    import { onMount } from 'svelte';
    import { CloudStorage } from '../../services/CloudStorage';

    // Support all theme values: system, light, dark, and custom themes (retro98, retroXP, classic2012, etc.)
    let theme = $state<string>('system');
    let initialized = $state(false);

    onMount(() => {
        // App.svelte already syncs theme on initial load, just read from localStorage
        const stored = CloudStorage.getItem('theme');
        if (stored) {
            theme = stored;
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
        // Cycle through: system -> light -> dark -> system
        if (theme === 'system') theme = 'light';
        else if (theme === 'light') theme = 'dark';
        else theme = 'system';
        
        CloudStorage.setItem('theme', theme);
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
    {#if theme === 'light'}
        ☀️
    {:else if theme === 'dark'}
        🌙
    {:else}
        🖥️
    {/if}
</button>

<style>
    .theme-btn {
        background: var(--button-bg);
        border: var(--button-border);
        color: var(--button-text);
        font-size: 18px;
        cursor: pointer;
        padding: 4px 8px;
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
