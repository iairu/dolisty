<script lang="ts">
    let { onclose } = $props<{ onclose: () => void }>();
    
    const shortcuts: { category: string; items: { key: string; description: string }[] }[] = [
        {
            category: 'Global',
            items: [
                { key: '⌘/Ctrl+R', description: 'Reload App' },
                { key: '⌘+Q', description: 'Quit App' },
                { key: '⌘/Ctrl+Z', description: 'Undo' },
                { key: '⌘/Ctrl+⇧ Shift+Z', description: 'Undo (alternative)' },
                { key: '⌘/Ctrl+Y', description: 'Redo' },
                { key: '⌘/Ctrl+⇧ Shift+Y', description: 'Redo (alternative)' },
                { key: 'Tab', description: 'Focus Task Input' },
                { key: 'Q', description: 'Quick Add task' },
                { key: 'M', description: 'Toggle Sidebar' },
                { key: '/', description: 'Focus Search' },
                { key: '?', description: 'Show keyboard shortcuts' },
                { key: 'Esc', description: 'Close modal / cancel' },
                { key: ',', description: 'Open Settings' },
            ]
        },
        {
            category: 'Navigation',
            items: [
                { key: 'G then I', description: 'Go to Inbox' },
                { key: 'G then T', description: 'Go to Today' },
                { key: 'G then U', description: 'Go to Upcoming' },
                { key: 'G then K', description: 'Go to Karma' },
                { key: 'G then A', description: 'Go to Activity' },
                { key: 'G then L', description: 'Go to Labels/Filters' },
            ]
        },
        {
            category: 'View',
            items: [
                { key: 'V then L', description: 'List View' },
                { key: 'V then B', description: 'Board View' },
                { key: 'V then C', description: 'Calendar View' },
                { key: 'H', description: 'Toggle Completed' },
            ]
        },
        {
            category: 'Task Modal',
            items: [
                { key: '⌘ Enter', description: 'Save task' },
                { key: 'Esc', description: 'Cancel / Close' },
                { key: 'D', description: 'Set Due Date' },
                { key: 'P', description: 'Focus Priority' },
                { key: 'S', description: 'Add Subtask' },
                { key: 'A', description: 'Add Attachment' },
            ]
        }
    ];
</script>

<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="backdrop" onclick={onclose}>
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <div class="panel" onclick={(e) => e.stopPropagation()} role="dialog" aria-modal="true" tabindex="-1">
        <div class="panel-header">
            <h2>Keyboard Shortcuts</h2>
            <button class="close-btn" onclick={onclose}>&times;</button>
        </div>
        <div class="panel-body">
            {#each shortcuts as section}
                <div class="section">
                    <h3 class="section-title">{section.category}</h3>
                    <ul class="shortcut-list">
                        {#each section.items as item}
                            <li class="shortcut-item">
                                <span class="description">{item.description}</span>
                                <kbd class="key">{item.key}</kbd>
                            </li>
                        {/each}
                    </ul>
                </div>
            {/each}
        </div>
    </div>
</div>

<style>
    .backdrop {
        position: fixed;
        inset: 0;
        background: rgba(0,0,0,0.4);
        z-index: 9998;
        display: flex;
        justify-content: center;
        align-items: center;
        backdrop-filter: blur(2px);
    }

    .panel {
        background: var(--color-bg-base);
        border: 1px solid var(--color-border);
        border-radius: 6px;
        box-shadow: 0 20px 60px rgba(0,0,0,0.25);
        width: 100%;
        max-width: 480px;
        max-height: 80vh;
        overflow: hidden;
        display: flex;
        flex-direction: column;
    }

    .panel-header {
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 16px 20px;
        border-bottom: 1px solid var(--color-divider);
    }
    .panel-header h2 {
        margin: 0;
        font-size: 16px;
        font-weight: 600;
        color: var(--color-text-primary);
    }

    .close-btn {
        background: none;
        border: none;
        font-size: 20px;
        color: var(--color-text-secondary);
        cursor: pointer;
        line-height: 1;
        padding: 2px 6px;
        border-radius: 4px;
    }
    .close-btn:hover { background: var(--color-bg-hover); }

    .panel-body {
        overflow-y: auto;
        padding: 12px 0;
    }

    .section {
        padding: 8px 20px;
    }

    .section-title {
        font-size: 11px;
        font-weight: 600;
        text-transform: uppercase;
        letter-spacing: 0.6px;
        color: var(--color-text-secondary);
        margin: 0 0 8px 0;
    }

    .shortcut-list {
        list-style: none;
        margin: 0 0 16px;
        padding: 0;
        display: flex;
        flex-direction: column;
        gap: 4px;
    }

    .shortcut-item {
        display: flex;
        justify-content: space-between;
        align-items: center;
        padding: 3px 8px;
        border-radius: 6px;
    }
    .shortcut-item:hover { background: var(--color-bg-hover); }

    .description {
        font-size: 13px;
        color: var(--color-text-primary);
    }

    .key {
        font-family: 'SF Mono', 'Fira Mono', 'Courier New', monospace;
        font-size: 11px;
        font-weight: 500;
        background: var(--color-bg-hover);
        border: 1px solid var(--color-border);
        border-radius: 4px;
        padding: 2px 7px;
        color: var(--color-text-secondary);
        white-space: nowrap;
        box-shadow: 0 1px 1px rgba(0,0,0,0.1);
    }
</style>
