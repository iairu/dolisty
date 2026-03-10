<script lang="ts">
    import { onMount } from 'svelte';
    import { activeAdapter } from '../../services/Adapter';
    import type { ActionLog, Project, ProjectGroup } from '../../lib/types';

    let logs = $state<ActionLog[]>([]);
    let loading = $state(true);
    let filter = $state<'all' | 'task' | 'project' | 'group' | 'undo' | 'redo'>('all');
    let showDetails = $state<string | null>(null);
    let showMore = $state(false);
    const INITIAL_DISPLAY_COUNT = 5;

    onMount(async () => {
        try {
            await Promise.race([
                refreshLogs(),
                new Promise((_, reject) => setTimeout(() => reject(new Error('Timeout loading history')), 3000))
            ]);
        } catch (e) {
            console.error("History loading failed:", e);
            if (logs.length === 0) logs = [];
        } finally {
            loading = false;
        }

        // Listen for updates
        const refreshHandler = async () => {
            try { logs = await activeAdapter.getActionLogs(); } catch(e) {}
        };
        window.addEventListener('taskToggled', refreshHandler);
        window.addEventListener('historyUpdated', refreshHandler);
        return () => {
            window.removeEventListener('taskToggled', refreshHandler);
            window.removeEventListener('historyUpdated', refreshHandler);
        };
    });

    async function refreshLogs() {
        logs = await activeAdapter.getActionLogs();
    }

    function getActionIcon(log: ActionLog): string {
        switch (log.actionType) {
            case 'completed': return '✓';
            case 'uncompleted': return '↶';
            case 'created': return '+';
            case 'deleted': return '🗑';
            case 'updated': return '✎';
            case 'renamed': return '📝';
            case 'moved': return '➜';
            case 'undo': return '↶';
            case 'redo': return '↷';
            default: return '•';
        }
    }

    function getActionColor(log: ActionLog): string {
        switch (log.actionType) {
            case 'completed': return 'var(--color-priority-4)';
            case 'uncompleted': return 'var(--color-text-secondary)';
            case 'created': return 'var(--color-primary)';
            case 'deleted': return 'var(--color-priority-1)';
            case 'updated': return 'var(--color-priority-3)';
            case 'renamed': return 'var(--color-priority-2)';
            case 'moved': return 'var(--color-priority-3)';
            case 'undo': return 'var(--color-text-secondary)';
            case 'redo': return 'var(--color-text-secondary)';
            default: return 'var(--color-text-secondary)';
        }
    }

    function getTargetType(log: ActionLog): string {
        if (log.projectId && !log.taskId) return 'project';
        if (log.groupId) return 'group';
        if (log.taskId) return 'task';
        return 'system';
    }

    function formatTimestamp(timestamp: Date | string): string {
        const date = new Date(timestamp);
        const now = new Date();
        const diff = now.getTime() - date.getTime();
        const minutes = Math.floor(diff / 60000);
        const hours = Math.floor(diff / 3600000);
        const days = Math.floor(diff / 86400000);

        if (minutes < 1) return 'Just now';
        if (minutes < 60) return `${minutes}m ago`;
        if (hours < 24) return `${hours}h ago`;
        if (days < 7) return `${days}d ago`;
        return date.toLocaleDateString();
    }

    function formatDetails(log: ActionLog): string {
        const parts: string[] = [];
        if (log.oldValue) parts.push(`From: ${log.oldValue}`);
        if (log.newValue) parts.push(`To: ${log.newValue}`);
        if (log.metadata) {
            if (log.metadata.priority) parts.push(`Priority: ${log.metadata.priority}`);
            if (log.metadata.dueDate) parts.push(`Due: ${new Date(log.metadata.dueDate).toLocaleDateString()}`);
            if (log.metadata.projectName) parts.push(`Project: ${log.metadata.projectName}`);
        }
        return parts.join(' • ');
    }

    let filteredLogs = $derived.by(() => {
        let result: ActionLog[];
        if (filter === 'all') result = logs;
        else if (filter === 'task') result = logs.filter(l => l.taskId);
        else if (filter === 'project') result = logs.filter(l => l.projectId && !l.taskId);
        else if (filter === 'group') result = logs.filter(l => l.groupId);
        else if (filter === 'undo' || filter === 'redo') {
            result = logs.filter(l => l.actionType === filter);
        } else {
            result = logs;
        }
        
        // Sort by timestamp descending (most recent first)
        result = [...result].sort((a, b) => {
            const dateA = new Date(a.timestamp).getTime();
            const dateB = new Date(b.timestamp).getTime();
            return dateB - dateA;
        });
        
        // Limit to initial count unless showMore is enabled
        if (!showMore && result.length > INITIAL_DISPLAY_COUNT) {
            result = result.slice(0, INITIAL_DISPLAY_COUNT);
        }
        
        return result;
    });

    let stats = $derived.by(() => {
        const today = new Date().toISOString().split('T')[0];
        return {
            total: logs.length,
            today: logs.filter(l => {
                const logDate = new Date(l.timestamp).toISOString().split('T')[0];
                return logDate === today;
            }).length,
            tasks: logs.filter(l => l.taskId).length,
            projects: logs.filter(l => l.projectId && !l.taskId).length,
            groups: logs.filter(l => l.groupId).length,
        };
    });
</script>

<div class="history-view">
    {#if loading}
        <div class="loading">Loading history…</div>
    {:else}
        <!-- Stats Header -->
        <div class="stats-header">
            <div class="stat-item">
                <span class="stat-value">{stats.total}</span>
                <span class="stat-label">Total Actions</span>
            </div>
            <div class="stat-item">
                <span class="stat-value">{stats.today}</span>
                <span class="stat-label">Today</span>
            </div>
            <div class="stat-item">
                <span class="stat-value">{stats.tasks}</span>
                <span class="stat-label">Tasks</span>
            </div>
            <div class="stat-item">
                <span class="stat-value">{stats.projects}</span>
                <span class="stat-label">Projects</span>
            </div>
            <div class="stat-item">
                <span class="stat-value">{stats.groups}</span>
                <span class="stat-label">Groups</span>
            </div>
        </div>

        <!-- Filter Tabs -->
        <div class="filter-tabs">
            <button class:active={filter === 'all'} onclick={() => filter = 'all'}>All</button>
            <button class:active={filter === 'task'} onclick={() => filter = 'task'}>Tasks</button>
            <button class:active={filter === 'project'} onclick={() => filter = 'project'}>Projects</button>
            <button class:active={filter === 'group'} onclick={() => filter = 'group'}>Groups</button>
            <button class:active={filter === 'undo'} onclick={() => filter = 'undo'}>Undo</button>
            <button class:active={filter === 'redo'} onclick={() => filter = 'redo'}>Redo</button>
        </div>

        <!-- History List -->
        <div class="history-list">
            {#if filteredLogs.length === 0}
                <div class="empty-state">
                    <p>No history entries yet</p>
                    <p class="empty-subtitle">Start completing tasks to see your activity!</p>
                </div>
            {:else}
                {#each filteredLogs as log (log.id)}
                    <div class="history-item" onclick={() => showDetails = showDetails === log.id ? null : log.id}>
                        <div class="history-icon" style="color: {getActionColor(log)}">
                            {getActionIcon(log)}
                        </div>
                        <div class="history-content">
                            <div class="history-header">
                                <span class="history-action" style="color: {getActionColor(log)}">
                                    {log.actionType}
                                </span>
                                <span class="history-time">{formatTimestamp(log.timestamp)}</span>
                            </div>
                            <div class="history-target">
                                {getTargetType(log)}: {log.taskName || log.projectName || log.groupName || 'Unknown'}
                            </div>
                            {#if showDetails === log.id && (log.oldValue || log.newValue || log.metadata)}
                                <div class="history-details">
                                    {formatDetails(log)}
                                </div>
                            {/if}
                        </div>
                    </div>
                {/each}
            {/if}
        </div>
        
        <!-- Show More Button -->
        {#if !showMore && logs.length > INITIAL_DISPLAY_COUNT}
            <div class="show-more-container">
                <button class="show-more-btn" onclick={() => showMore = true}>
                    Show {logs.length - INITIAL_DISPLAY_COUNT} more
                </button>
            </div>
        {:else if showMore}
            <div class="show-more-container">
                <button class="show-more-btn" onclick={() => showMore = false}>
                    Show less
                </button>
            </div>
        {/if}
    {/if}
</div>

<style>
    .history-view {
        flex: 1;
        overflow-y: auto;
        padding: var(--spacing-lg);
        padding-bottom: 80px;
        display: flex;
        flex-direction: column;
        gap: var(--spacing-lg);
    }

    .loading {
        color: var(--color-text-secondary);
        padding: 40px;
        text-align: center;
    }

    .stats-header {
        display: grid;
        grid-template-columns: repeat(5, 1fr);
        gap: var(--spacing-md);
        padding: var(--spacing-md);
        background: var(--color-bg-sidebar);
        border: var(--button-border);
        border-radius: var(--border-radius-base);
        box-shadow: var(--card-shadow);
    }

    :root[data-theme="retro98"] .stats-header {
        border: var(--border-outset);
    }

    .stat-item {
        display: flex;
        flex-direction: column;
        align-items: center;
        gap: 4px;
    }

    .stat-value {
        font-size: 24px;
        font-weight: 700;
        color: var(--color-primary);
    }

    .stat-label {
        font-size: 11px;
        color: var(--color-text-secondary);
        text-transform: uppercase;
        letter-spacing: 0.5px;
    }

    .filter-tabs {
        display: flex;
        gap: var(--spacing-xs);
        padding: var(--spacing-xs);
        background: var(--color-bg-sidebar);
        border-radius: var(--border-radius-base);
        border: var(--button-border);
    }

    :root[data-theme="retro98"] .filter-tabs {
        border: var(--border-outset);
    }

    .filter-tabs button {
        flex: 1;
        padding: 3px 12px;
        border: none;
        background: transparent;
        color: var(--color-text-secondary);
        font-size: 13px;
        font-weight: 500;
        border-radius: var(--button-radius);
        cursor: pointer;
        transition: all 0.2s;
    }

    .filter-tabs button.active {
        background: var(--color-primary);
        color: var(--color-text-on-primary);
    }

    .filter-tabs button:hover:not(.active) {
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
    }

    .history-list {
        display: flex;
        flex-direction: column;
        gap: var(--spacing-xs);
    }

    .history-item {
        display: flex;
        gap: var(--spacing-sm);
        padding: var(--spacing-sm) var(--spacing-md);
        background: var(--color-bg-sidebar);
        border: var(--button-border);
        border-radius: var(--border-radius-base);
        cursor: pointer;
        transition: all 0.2s;
    }

    :root[data-theme="retro98"] .history-item {
        border: var(--border-outset);
    }

    .history-item:hover {
        background: var(--color-bg-hover);
        transform: translateX(4px);
    }

    .history-icon {
        width: 32px;
        height: 32px;
        display: flex;
        align-items: center;
        justify-content: center;
        font-size: 16px;
        font-weight: 700;
        background: var(--color-bg-base);
        border-radius: var(--button-radius);
        flex-shrink: 0;
    }

    .history-content {
        flex: 1;
        min-width: 0;
        display: flex;
        flex-direction: column;
        gap: 4px;
    }

    .history-header {
        display: flex;
        justify-content: space-between;
        align-items: center;
    }

    .history-action {
        font-size: 12px;
        font-weight: 600;
        text-transform: uppercase;
        letter-spacing: 0.5px;
    }

    .history-time {
        font-size: 11px;
        color: var(--color-text-secondary);
    }

    .history-target {
        font-size: 13px;
        color: var(--color-text-primary);
    }

    .history-details {
        font-size: 11px;
        color: var(--color-text-secondary);
        padding-top: var(--spacing-xs);
        border-top: 1px solid var(--color-divider);
        margin-top: var(--spacing-xs);
    }

    .empty-state {
        padding: 40px;
        text-align: center;
        color: var(--color-text-secondary);
    }

    .empty-subtitle {
        font-size: 12px;
        margin-top: 8px;
        opacity: 0.8;
    }

    .show-more-container {
        display: flex;
        justify-content: center;
        padding: var(--spacing-md);
    }

    .show-more-btn {
        padding: 10px 24px;
        background: var(--color-bg-sidebar);
        border: var(--button-border);
        border-radius: var(--button-radius);
        color: var(--color-text-primary);
        font-size: 13px;
        font-weight: 500;
        cursor: pointer;
        transition: all 0.2s;
    }

    .show-more-btn:hover {
        background: var(--color-bg-hover);
        border-color: var(--color-primary);
    }

    :root[data-theme="retro98"] .show-more-btn {
        border: var(--border-outset);
    }

    @media (max-width: 768px) {
        .stats-header {
            grid-template-columns: repeat(3, 1fr);
        }

        .filter-tabs {
            flex-wrap: wrap;
        }

        .filter-tabs button {
            flex: 0 0 calc(33.333% - 4px);
        }

        .history-item {
            flex-direction: column;
            align-items: flex-start;
            gap: var(--spacing-sm);
        }

        .history-header {
            flex-direction: column;
            align-items: flex-start;
            gap: 4px;
        }

        .history-icon {
            width: 28px;
            height: 28px;
            font-size: 14px;
        }

        .history-target {
            font-size: 12px;
        }

        .history-action {
            font-size: 11px;
        }
    }

    @media (max-width: 480px) {
        .stats-header {
            grid-template-columns: 1fr;
            gap: var(--spacing-sm);
        }

        .stat-card {
            padding: var(--spacing-sm);
        }

        .stat-number {
            font-size: 20px;
        }

        .stat-label {
            font-size: 9px;
        }

        .filter-tabs button {
            flex: 0 0 calc(50% - 4px);
            font-size: 11px;
            padding: 6px 8px;
        }

        .history-log {
            padding: var(--spacing-sm);
        }

        .history-item {
            padding: var(--spacing-sm);
        }

        .history-target {
            font-size: 11px;
            word-wrap: break-word;
        }

        .history-details {
            font-size: 10px;
        }
    }
</style>
