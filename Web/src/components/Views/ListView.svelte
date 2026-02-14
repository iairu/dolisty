<script lang="ts">
    import { createEventDispatcher } from 'svelte';
    import TaskNode from './TaskNode.svelte';
    import type { TodoItem } from '../../lib/types';
    import { flip } from 'svelte/animate';

    export let tasks: TodoItem[] = [];
    
    // Interface needed for TaskNode
    interface TreeItem extends TodoItem {
        children: TreeItem[];
    }

    const dispatch = createEventDispatcher();

    // Re-run whenever tasks change
    $: tree = buildTree(tasks);

    function buildTree(allItems: TodoItem[]): TreeItem[] {
        const itemMap = new Map<string, TreeItem>();
        const roots: TreeItem[] = [];

        // 1. Initialize map with existing items
        // We clone items to avoid mutating the original array with circular refs if we aren't careful
        // And to ensure we start with empty children array
        allItems.forEach(item => {
            itemMap.set(item.id, { ...item, children: [] });
        });

        // 2. Build hierarchy
        allItems.forEach(item => {
            const node = itemMap.get(item.id)!;
            // Only nest if parent exists IN THE CURRENT LIST
            if (item.parentId && itemMap.has(item.parentId)) {
                const parent = itemMap.get(item.parentId)!;
                parent.children.push(node);
            } else {
                roots.push(node);
            }
        });

        // 3. Sort logic
        const sortFn = (a: TreeItem, b: TreeItem) => {
             // Kanban order check
             if (a.kanbanOrder !== b.kanbanOrder) return a.kanbanOrder - b.kanbanOrder;
             // Date check
             return new Date(a.createdDate).getTime() - new Date(b.createdDate).getTime();
        };

        const sortRecursive = (nodes: TreeItem[]) => {
            nodes.sort(sortFn);
            nodes.forEach(node => sortRecursive(node.children));
        };
        
        sortRecursive(roots);
        return roots;
    }

    function handleToggle(event: CustomEvent<TodoItem>) {
        dispatch('toggle', event.detail);
    }
</script>

<div class="list-view">
    {#each tree as node (node.id)}
        <div animate:flip={{duration: 200}}>
            <TaskNode {node} on:toggle={handleToggle} on:edit on:contextmenu />
        </div>
    {/each}
</div>

<style>
    .list-view {
        display: flex;
        flex-direction: column;
    }
</style>
