<script lang="ts">
    interface Props {
        key: string;
        position?: 'right' | 'left' | 'top' | 'bottom';
        visible?: boolean;
    }
    let { key, position = 'right', visible = true } = $props<Props>();

    function formatKey(k: string) {
        if (k === 'Enter') return '↵';
        if (k === 'Escape') return 'Esc';
        if (k === 'ArrowUp') return '↑';
        if (k === 'ArrowDown') return '↓';
        if (k === 'ArrowLeft') return '←';
        if (k === 'ArrowRight') return '→';
        return k.toUpperCase();
    }
</script>

{#if visible}
    <span class="shortcut-hint pos-{position}" aria-hidden="true">
        {formatKey(key)}
    </span>
{/if}

<style>
    .shortcut-hint {
        display: inline-flex;
        align-items: center;
        justify-content: center;
        background: rgba(128, 128, 128, 0.15);
        color: var(--color-text-secondary);
        font-family: var(--font-family-mono, monospace);
        font-size: 9px;
        padding: 1px 4px;
        border-radius: 3px;
        line-height: 1;
        pointer-events: none;
        user-select: none;
        font-weight: 500;
        margin-left: 4px;
        vertical-align: middle;
        border: 1px solid rgba(128, 128, 128, 0.2);
    }

    /* Positions for absolute placement if needed */
    .shortcut-hint.pos-top {
        position: absolute;
        top: -8px;
        right: -8px;
    }

    :global(button:hover) .shortcut-hint {
        color: var(--color-text-primary);
        background: rgba(128, 128, 128, 0.25);
    }
</style>
