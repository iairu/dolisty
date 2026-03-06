<script lang="ts">
    import { onMount } from 'svelte';
    import ShortcutHint from '../UI/ShortcutHint.svelte';

    let { 
        title = 'Confirm Action', 
        message = 'Are you sure you want to proceed?', 
        confirmLabel = 'Confirm', 
        cancelLabel = 'Cancel', 
        type = 'danger', // 'danger' | 'info'
        onconfirm, 
        oncancel 
    } = $props<{
        title?: string,
        message?: string,
        confirmLabel?: string,
        cancelLabel?: string,
        type?: 'danger' | 'info',
        onconfirm: () => void,
        oncancel: () => void
    }>();

    onMount(() => {
        const handleKeydown = (e: KeyboardEvent) => {
            if (e.key === 'Escape') {
                oncancel();
            }
            if (e.key === 'Enter') {
                onconfirm();
            }
        };
        window.addEventListener('keydown', handleKeydown);
        return () => window.removeEventListener('keydown', handleKeydown);
    });
</script>

<!-- svelte-ignore a11y_click_events_have_key_events -->
<div class="modal-backdrop" role="button" tabindex="0" onclick={oncancel}>
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <div class="modal-container" role="dialog" aria-modal="true" tabindex="-1" onclick={(e) => e.stopPropagation()}>
        <div class="modal-header">
            <span class="title">{title}</span>
            <button class="close-btn" onclick={oncancel}>&times;</button>
        </div>
        <div class="modal-body">
            <p>{message}</p>
        </div>
        <div class="modal-footer">
            <button class="btn secondary" onclick={oncancel}>
                {cancelLabel} <ShortcutHint key="Esc" />
            </button>
            <button class="btn primary {type}" onclick={onconfirm}>
                {confirmLabel} <ShortcutHint key="Enter" />
            </button>
        </div>
    </div>
</div>

<style>
    .modal-backdrop {
        position: fixed;
        top: 0; left: 0; right: 0; bottom: 0;
        background: rgba(0,0,0,0.5);
        display: flex;
        justify-content: center;
        align-items: center;
        z-index: 3000;
        backdrop-filter: blur(2px);
    }

    .modal-container {
        width: 100%;
        max-width: 400px;
        background: var(--color-bg-base);
        border-radius: var(--border-radius-base);
        box-shadow: var(--shadow-modal);
        animation: scaleIn 0.2s ease-out;
        overflow: hidden;
    }

    :root[data-theme="retro98"] .modal-container {
        border: var(--border-outset);
        background: #c0c0c0;
    }

    .modal-header {
        padding: 12px 16px;
        display: flex;
        justify-content: space-between;
        align-items: center;
        border-bottom: 1px solid var(--color-divider);
        background: var(--color-bg-sidebar);
    }
    
    :root[data-theme="retro98"] .modal-header {
        background: var(--win98-blue);
        color: white;
        padding: 4px 6px;
    }

    .title {
        font-weight: 700;
        font-size: 14px;
    }

    .close-btn {
        background: none;
        border: none;
        font-size: 20px;
        cursor: pointer;
        color: var(--color-text-secondary);
        display: flex;
        align-items: center;
    }
    
    :root[data-theme="retro98"] .close-btn {
        border: var(--border-outset);
        background: #c0c0c0;
        width: 16px; height: 16px;
        font-size: 12px;
        justify-content: center;
        color: black;
    }

    .modal-body {
        padding: 24px 20px;
        text-align: center;
    }

    .modal-body p {
        margin: 0;
        font-size: 15px;
        line-height: 1.5;
        color: var(--color-text-primary);
    }

    .modal-footer {
        padding: 12px 16px;
        display: flex;
        justify-content: flex-end;
        gap: 12px;
        border-top: 1px solid var(--color-divider);
        background: var(--color-bg-sidebar);
    }

    .btn {
        padding: 8px 16px;
        border-radius: var(--button-radius);
        cursor: pointer;
        font-weight: 600;
        font-size: 13px;
        border: var(--button-border);
        display: flex;
        align-items: center;
        gap: 6px;
    }

    .btn.secondary {
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
    }

    .btn.primary.danger {
        background: var(--color-priority-1);
        color: white;
        border: none;
    }
    
    .btn.primary.info {
        background: var(--color-primary);
        color: white;
        border: none;
    }

    @keyframes scaleIn {
        from { transform: scale(0.95); opacity: 0; }
        to { transform: scale(1); opacity: 1; }
    }
</style>
