<script lang="ts">
    import { createEventDispatcher } from 'svelte';
    import TaskNode from './TaskNode.svelte';
    import type { TodoItem } from '../../lib/types';
    import { flip } from 'svelte/animate';

    export let tasks: TodoItem[] = [];
    export let projects: any[] = []; // Pass projects logic
    
    // Convert flat list to tree using Map
    $: taskMap = new Map(tasks.map(t => [t.id, t]));
    
    // Build children map
    $: childrenMap = ((): Map<string, TodoItem[]> => {
        const map = new Map<string, TodoItem[]>();
        tasks.forEach(t => {
            if (t.parentId) {
                if (!map.has(t.parentId)) map.set(t.parentId, []);
                map.get(t.parentId)!.push(t);
            }
        });
        // Sort children? No, App sorts them.
        // But App sorts the flat list.
        // If parent A comes before parent B, simple.
        // But children of A need to be sorted amongst themselves.
        // "tasks" is sorted. So items in "tasks" are in order C, B, A... 
        // If we push to array in that order, they remain sorted?
        // Yes. `tasks.forEach` iterates in sorted order.
        // So children arrays will be sorted correctly.
        return map;
    })();
    
    // Find roots - preserve order from input (which is sorted by App)
    $: rootTasks = tasks.filter(t => !t.parentId);

    const dispatch = createEventDispatcher();

    function handleToggle(event: CustomEvent<TodoItem>) {
        dispatch('toggle', event.detail);
    }
</script>

<div class="list-view">
    {#each rootTasks as task (task.id)}
        <div animate:flip={{duration: 200}}>
            <TaskNode 
                {task} 
                {childrenMap}
                {projects}
                on:toggle={handleToggle} 
                on:edit 
                on:contextmenu 
            />
        </div>
    {/each}
</div>

<style>
    .list-view {
        display: flex;
        flex-direction: column;
    }
</style>
