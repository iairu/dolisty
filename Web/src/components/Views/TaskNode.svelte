<script lang="ts">
    import { createEventDispatcher } from 'svelte';
    import TaskItem from '../Task/TaskItem.svelte';
    import type { TodoItem } from '../../lib/types';
    import { flip } from 'svelte/animate';

    // Defined locally since we can't import the interface easily if not exported from types
    interface TreeItem extends TodoItem {
        children: TreeItem[];
    }

    export let node: TreeItem;
    export let level = 0;

    const dispatch = createEventDispatcher();

    function handleToggle(event: CustomEvent<TodoItem>) {
        dispatch('toggle', event.detail);
    }
</script>

<div class="task-node">
    <TaskItem task={node} on:toggle={handleToggle} on:edit on:contextmenu />
    
    {#if node.children && node.children.length > 0}
        <div class="nested">
            {#each node.children as child (child.id)}
                <div animate:flip={{duration: 200}}>
                    <svelte:self node={child} level={level + 1} on:toggle={handleToggle} on:edit on:contextmenu />
                </div>
            {/each}
        </div>
    {/if}
</div>

<style>
    .nested {
        padding-left: 28px; /* Indent size matches checkbox width + gap */
        border-left: 1px solid var(--color-divider);
        margin-left: 12px;
    }
    :global(.task-node:last-child > .nested) {
        border-left: none; /* Optional: Don't show line if last child? Preference. */
    }
</style>
