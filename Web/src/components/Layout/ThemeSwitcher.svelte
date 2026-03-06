<script lang="ts">
    import { onMount } from 'svelte';
    import { CloudStorage } from '../../services/CloudStorage';

    let theme: 'system' | 'light' | 'dark' = 'system';

    onMount(() => {
        const stored = CloudStorage.getItem('theme');
        if (stored === 'light' || stored === 'dark') {
            theme = (stored as 'light' | 'dark');
        }
        applyTheme(theme);
    });

    function toggleTheme() {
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

<button class="theme-btn" on:click={toggleTheme} title="Toggle Theme: {theme}">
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

    :root[data-theme="win98"] .theme-btn:active {
        border: var(--border-inset);
    }
</style>
