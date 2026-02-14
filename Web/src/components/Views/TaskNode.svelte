<script lang="ts">
    import { createEventDispatcher } from 'svelte';
    import TaskItem from '../Task/TaskItem.svelte';
    import type { TodoItem } from '../../lib/types';
    import { flip } from 'svelte/animate';

    // Defined locally since we can't import the interface easily if not exported from types
    // interface TreeItem extends TodoItem {
    //     children: TreeItem[];
    // }

    export let task: TodoItem;
    export let childrenMap: Map<string, TodoItem[]>;
    export let level: number = 0;
    export let projects: any[] = []; // Prop
    
    const dispatch = createEventDispatcher();
    let isExpanded = true;
    
    function toggleExpanded() {
        isExpanded = !isExpanded;
    }
    
    // Helper
    $: children = childrenMap.get(task.id) || [];
    $: hasChildren = children.length > 0;
    $: projectName = projects.find(p => p.id === task.projectId)?.name || (task.projectId ? 'Unknown' : undefined);
    // Note: 'undefined' so it doesn't show ID if not found, or show nothing if Inbox?
    // User wants "Inbox always exists". 
    // If task.projectId is null, it's Inbox.
    // Should we show #Inbox tag? Maybe only if context is generic (Search)?
    // Let's pass it.

    function handleToggle(event: CustomEvent<TodoItem>) {
        dispatch('toggle', event.detail);
    }
</script>

<div class="task-node" style="padding-left: {level * 20}px">
     <div class="node-content">
        {#if hasChildren}
            <button class="expand-btn" on:click={toggleExpanded}>
                {isExpanded ? '▼' : '▶'}
            </button>
        {:else}
            <span class="spacer"></span>
        {/if}
        
        <TaskItem 
            {task} 
            projectName={projectName}
            on:toggle={handleToggle} 
            on:edit 
            on:contextmenu
        />
     </div>
     
     {#if isExpanded && hasChildren}
        {#each children as child (child.id)}
            <div animate:flip={{duration: 200}}>
                <svelte:self 
                    task={child} 
                    {childrenMap} 
                    {projects}
                    level={level + 1}
                    on:toggle={handleToggle} 
                    on:edit 
                    on:contextmenu
                />
            </div>
        {/each}
     {/if}
</div>

<style>
    .task-node {
        /* display: flex; */
        /* align-items: center; */
        /* gap: 8px; */
        /* padding: 4px 0; */
    }

    .node-content {
        display: flex;
        align-items: center;
        gap: 8px;
        padding: 4px 0;
    }

    .expand-btn {
        background: none;
        border: none;
        cursor: pointer;
        font-size: 0.8em;
        padding: 0 4px;
        color: var(--color-text-secondary);
        width: 20px; /* Fixed width to prevent shifting */
        text-align: center;
    }

    .spacer {
        width: 20px; /* Matches expand-btn width */
        display: inline-block;
    }

    /* .nested {
        padding-left: 28px;
        border-left: 1px solid var(--color-divider);
        margin-left: 12px;
    } */
    :global(.task-node:last-child > .nested) {
        border-left: none; /* Optional: Don't show line if last child? Preference. */
    }
</style>
