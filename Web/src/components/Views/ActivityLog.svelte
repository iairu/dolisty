<script lang="ts">
    import { onMount } from 'svelte';
    import type { ActionLog, Project } from '../../lib/types';
    import { activeAdapter } from '../../services/Adapter';

    let { projects = [] } = $props<{ projects: Project[] }>();

    let logs = $state<ActionLog[]>([]);
    let loading = $state(true);

    // Filters
    let filterProject = $state('');
    let filterAction = $state('');
    let filterDate = $state('');

    async function refreshLogs() {
        logs = await activeAdapter.getActionLogs();
    }

    onMount(async () => {
        await refreshLogs();
        loading = false;
        window.addEventListener('taskToggled', refreshLogs);
        return () => window.removeEventListener('taskToggled', refreshLogs);
    });

    const actionLabels: Record<string, string> = {
        created: '✏️ Created',
        completed: '✅ Completed',
        uncompleted: '↩️ Uncompleted',
        deleted: '🗑️ Deleted',
        updated: '🔄 Updated',
    };

    const actionColors: Record<string, string> = {
        created: 'var(--color-priority-3)',
        completed: '#22c55e',
        uncompleted: 'var(--color-priority-2)',
        deleted: 'var(--color-priority-1)',
        updated: 'var(--color-text-secondary)',
    };

    function timeAgo(date: Date | string): string {
        const seconds = Math.floor((Date.now() - new Date(date).getTime()) / 1000);
        if (seconds < 60) return 'just now';
        const minutes = Math.floor(seconds / 60);
        if (minutes < 60) return `${minutes}m ago`;
        const hours = Math.floor(minutes / 60);
        if (hours < 24) return `${hours}h ago`;
        const days = Math.floor(hours / 24);
        return days === 1 ? 'yesterday' : `${days}d ago`;
    }

    function toDateStr(d: Date | string): string {
        return new Date(d).toISOString().split('T')[0];
    }

    function getProjectName(id?: string): string {
        if (!id) return 'Inbox';
        return projects.find(p => p.id === id)?.name ?? 'Unknown';
    }

    let filteredLogs = $derived.by(() => {
        let result = [...logs].reverse(); // Most recent first
        if (filterAction) result = result.filter(l => l.actionType === filterAction);
        if (filterProject) result = result.filter(l => (l.projectId ?? '') === filterProject);
        if (filterDate) result = result.filter(l => toDateStr(l.timestamp) === filterDate);
        return result;
    });

    let groupedLogs = $derived.by(() => {
        const groups: { date: string; logs: ActionLog[] }[] = [];
        for (const log of filteredLogs) {
            const date = toDateStr(log.timestamp);
            const group = groups.find(g => g.date === date);
            if (group) group.logs.push(log);
            else groups.push({ date, logs: [log] });
        }
        return groups;
    });

    function formatGroupDate(dateStr: string): string {
        const today = toDateStr(new Date());
        const yesterday = toDateStr(new Date(Date.now() - 86400000));
        if (dateStr === today) return 'Today';
        if (dateStr === yesterday) return 'Yesterday';
        return new Date(dateStr).toLocaleDateString(undefined, { weekday: 'long', month: 'short', day: 'numeric' });
    }
</script>

<div class="activity-log">
    <div class="filters">
            <select bind:value={filterAction}>
                <option value="">All Actions</option>
                {#each Object.entries(actionLabels) as [key, label]}
                    <option value={key}>{label}</option>
                {/each}
            </select>
            <select bind:value={filterProject}>
                <option value="">All Projects</option>
                {#each projects as p}
                    <option value={p.id}>{p.name}</option>
                {/each}
            </select>
            <input type="date" bind:value={filterDate} title="Filter by date" />
            {#if filterAction || filterProject || filterDate}
                <button class="clear-filters" onclick={() => { filterAction = ''; filterProject = ''; filterDate = ''; }}>
                    Clear
                </button>
            {/if}
        </div>
    {#if loading}
        <div class="empty-state">Loading activity…</div>
    {:else if groupedLogs.length === 0}
        <div class="empty-state">
            <div class="empty-icon">📋</div>
            <div>No activity found</div>
            <div class="empty-sub">Complete tasks to see your history here</div>
        </div>
    {:else}
        <div class="log-timeline">
            {#each groupedLogs as group (group.date)}
                <div class="group">
                    <div class="group-date">{formatGroupDate(group.date)}</div>
                    <div class="group-entries">
                        {#each group.logs as log (log.id)}
                            <div class="log-entry">
                                <div class="entry-dot" style="background: {actionColors[log.actionType] ?? 'var(--color-text-secondary)'}"></div>
                                <div class="entry-content">
                                    <span class="entry-label" style="color: {actionColors[log.actionType]}">
                                        {actionLabels[log.actionType] ?? log.actionType}
                                    </span>
                                    <span class="entry-project">{getProjectName(log.projectId)}</span>
                                    <span class="entry-time">{timeAgo(log.timestamp)}</span>
                                </div>
                                {#if log.fieldChanged}
                                    <div class="entry-detail">
                                        <span class="field-changed">{log.fieldChanged}:</span>
                                        <span class="old-val">{String(log.oldValue ?? '')}</span>
                                        <span class="arrow">→</span>
                                        <span class="new-val">{String(log.newValue ?? '')}</span>
                                    </div>
                                {/if}
                            </div>
                        {/each}
                    </div>
                </div>
            {/each}
        </div>
    {/if}
</div>

<style>
    .activity-log {
        flex: 1;
        overflow-y: auto;
        padding: var(--spacing-lg);
        padding-bottom: 80px;
    }



    .filters {
        display: flex;
        flex-wrap: wrap;
        gap: var(--spacing-sm);
        align-items: center;
    }

    select, input[type="date"] {
        padding: 3px 12px;
        border: var(--button-border);
        border-radius: var(--button-radius);
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
        font-size: var(--font-size-sm);
        cursor: pointer;
        transition: border-color 0.2s, background-color 0.2s;
    }
    :root[data-theme="retro98"] select, 
    :root[data-theme="retro98"] input[type="date"] {
        border: var(--border-inset);
        background: white;
        border-radius: 0;
    }
    select:focus, input[type="date"]:focus {
        outline: 2px solid var(--color-primary);
        outline-offset: 0;
        background-color: var(--color-bg-base);
    }

    .clear-filters {
        font-size: var(--font-size-sm);
        border: var(--button-border);
        border-radius: var(--button-radius);
        padding: 6px 12px;
        background: var(--color-bg-hover);
        color: var(--color-text-secondary);
        cursor: pointer;
        transition: all 0.2s;
    }
    .clear-filters:hover {
        opacity: 0.8;
        background: var(--color-border);
    }
    :root[data-theme="retro98"] .clear-filters {
        border: var(--border-outset);
        background: #c0c0c0;
        border-radius: 0;
        color: black;
    }
    :root[data-theme="retro98"] .clear-filters:active {
        border: var(--border-inset);
    }

    .empty-state {
        display: flex;
        flex-direction: column;
        align-items: center;
        padding: 60px 0;
        color: var(--color-text-secondary);
        gap: var(--spacing-sm);
    }

    .empty-icon {
        font-size: 48px;
    }

    .empty-sub {
        font-size: var(--font-size-sm);
        opacity: 0.8;
    }

    .log-timeline {
        display: flex;
        flex-direction: column;
        gap: var(--spacing-lg);
    }

    .group-date {
        font-size: var(--font-size-sm);
        font-weight: 700;
        color: var(--color-text-secondary);
        text-transform: uppercase;
        letter-spacing: 0.5px;
        margin-bottom: var(--spacing-sm);
        padding: 8px var(--spacing-md);
        border-bottom: 1px solid var(--color-divider);
        background: var(--color-bg-sidebar);
    }
    :root[data-theme="retro98"] .group-date {
        border-bottom: var(--border-inset);
        background: #c0c0c0;
        color: black;
        font-size: 11px;
    }

    .group-entries {
        display: flex;
        flex-direction: column;
        gap: 2px;
    }

    .log-entry {
        display: flex;
        align-items: flex-start;
        gap: var(--spacing-sm);
        padding: 8px var(--spacing-sm);
        border-radius: 4px;
        transition: background 0.15s;
    }

    .log-entry:hover {
        background: var(--color-bg-hover);
    }

    .entry-dot {
        width: 8px;
        height: 8px;
        border-radius: 50%;
        margin-top: 5px;
        flex-shrink: 0;
    }

    .entry-content {
        flex: 1;
        display: flex;
        align-items: baseline;
        gap: 8px;
        flex-wrap: wrap;
    }

    .entry-label {
        font-size: var(--font-size-sm);
        font-weight: 600;
    }

    .entry-project {
        font-size: var(--font-size-xs);
        color: var(--color-text-secondary);
        background: var(--color-bg-hover);
        border: var(--button-border);
        padding: 1px 6px;
        border-radius: var(--button-radius);
    }
    :root[data-theme="retro98"] .entry-project {
        border: var(--border-inset);
        background: white;
        color: black;
        border-radius: 0;
    }

    .entry-time {
        font-size: var(--font-size-xs);
        color: var(--color-text-secondary);
        margin-left: auto;
    }

    .entry-detail {
        width: 100%;
        padding-left: 16px;
        font-size: 12px;
        color: var(--color-text-secondary);
        display: flex;
        gap: 4px;
        align-items: center;
    }

    .field-changed { font-weight: 600; }
    .old-val { text-decoration: line-through; opacity: 0.7; }
    .new-val { color: var(--color-priority-3); font-weight: 500; }
    .arrow { opacity: 0.5; }

    /* Make activity log take full height on small screens */
    @media (max-width: 600px) {
        .activity-log {
            padding-bottom: 40px;
            max-height: calc(100vh - 120px); /* Account for header */
        }
    }
</style>
