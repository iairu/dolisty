<script lang="ts">
    import { onMount } from 'svelte';

    let theme: 'system' | 'light' | 'dark' = 'system';

    onMount(() => {
        const stored = localStorage.getItem('theme');
        if (stored === 'light' || stored === 'dark') {
            theme = stored;
        }
        applyTheme(theme);
    });

    function toggleTheme() {
        if (theme === 'system') theme = 'light';
        else if (theme === 'light') theme = 'dark';
        else theme = 'system';
        
        localStorage.setItem('theme', theme);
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
        background: none;
        border: none;
        font-size: 18px;
        cursor: pointer;
        padding: 4px;
        border-radius: 4px;
        opacity: 0.6;
    }
    
    .theme-btn:hover {
        background-color: var(--color-bg-hover);
        opacity: 1;
    }
</style>
