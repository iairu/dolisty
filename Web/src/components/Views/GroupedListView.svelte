<script lang="ts">
    import { createEventDispatcher } from 'svelte';
    import TaskItem from '../Task/TaskItem.svelte';
    import type { TodoItem } from '../../lib/types';
    import { flip } from 'svelte/animate';

    export let groups: { name: string, tasks: TodoItem[] }[] = [];
    export let projects: any[] = [];

    const dispatch = createEventDispatcher();

    function handleToggle(event: CustomEvent<TodoItem>) {
// ...
// Template
            {#each group.tasks as task (task.id)}
                <div animate:flip={{duration: 200}}>
                     <TaskItem 
                        {task} 
                        projectName={projects.find(p => p.id === task.projectId)?.name || (task.projectId ? 'Unknown' : 'Inbox')}
                        on:toggle 
                        on:edit 
                        on:contextmenu
                    />
                </div>
            {/each}
        dispatch('toggle', event.detail);
    }
</script>

<div class="grouped-list-view">
    {#each groups as group (group.name)}
        <div class="group-section">
            <div class="group-header">{group.name} <span class="count">{group.tasks.length}</span></div>
            {#each group.tasks as task (task.id)}
                <div animate:flip={{duration: 200}}>
                     <TaskItem 
                        {task} 
                        projectName={projects.find(p => p.id === task.projectId)?.name || (task.projectId ? 'Unknown' : 'Inbox')}
                        on:toggle 
                        on:edit 
                        on:contextmenu
                    />
                </div>
            {/each}
        </div>
    {/each}
    {#if groups.length === 0}
        <div class="empty-state">No tasks to group!</div>
    {/if}
</div>

<style>
    .grouped-list-view {
        padding-bottom: 50px;
    }
    .group-section {
        margin-bottom: 24px;
    }
    .group-header {
        font-size: var(--font-size-md);
        font-weight: 600;
        border-bottom: 1px solid var(--color-divider);
        padding-bottom: 8px;
        margin-bottom: 12px;
        color: var(--color-text-primary);
        display: flex;
        gap: 8px;
        align-items: center;
    }
    .count {
        font-size: 12px;
        color: var(--color-text-secondary);
        font-weight: 400;
        background: var(--color-bg-sidebar);
        padding: 2px 6px;
        border-radius: 10px;
    }
    .empty-state {
        text-align: center;
        color: var(--color-text-secondary);
        margin-top: 40px;
    }
</style>
