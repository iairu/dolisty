<script lang="ts">
    import { createEventDispatcher } from 'svelte';
    import TaskItem from '../Task/TaskItem.svelte';
    import type { TodoItem } from '../../lib/types';
    import { dndzone, type DndEvent } from 'svelte-dnd-action';

    export let task: TodoItem;
    export let childrenMap: Map<string, TodoItem[]>;
    export let level: number = 0;
    export let projects: any[] = [];
    export let isSelected: boolean = false;
    export let isSelectedFn: ((taskId: string) => boolean) | undefined = undefined;
    export let onToggleSelect: ((taskId: string) => void) | undefined = undefined;

    const dispatch = createEventDispatcher();
    let isExpanded = true;
    
    function toggleExpanded() {
        isExpanded = !isExpanded;
    }
    
    // Reactive derived children
    $: children = childrenMap.get(task.id) || [];
    $: hasChildren = children.length > 0;
    $: projectName = projects.find(p => p.id === task.projectId)?.name || (task.projectId ? 'Unknown' : undefined);
    $: currentIsSelected = isSelectedFn ? isSelectedFn(task.id) : isSelected;

    function handleToggle(event: CustomEvent<TodoItem>) {
        dispatch('toggle', event.detail);
    }

    function handleConsider(e: CustomEvent<DndEvent<TodoItem>>) {
        children = e.detail.items;
    }

    function handleFinalize(e: CustomEvent<DndEvent<TodoItem>>) {
        children = e.detail.items;
        // Dispatch an event to let the parent/App know a drag finalized in this zone
        // For deep nesting, we need the task ID of the moved item and the new parent ID.
        // We'll dispatch a generic 'reorder' or 'move' that App can catch.
        // We actually need to figure out WHICH item dropped. For now, we'll just dispatch a nested reorder event.
        dispatch('nestedReorder', {
             parentId: task.id,
             items: children
        });
    }
</script>

<div class="task-node" style="padding-left: {level * 20}px">
     <div class="node-content">
        {#if hasChildren}
            <button class="expand-btn" onclick={toggleExpanded}>
                {isExpanded ? '▼' : '▶'}
            </button>
        {:else}
            <span class="spacer"></span>
        {/if}
        
        <TaskItem
            {task}
            projectName={projectName}
            isSelected={currentIsSelected}
            onToggleSelect={onToggleSelect}
            on:toggle={handleToggle}
            on:edit={(e) => dispatch('edit', e.detail)}
            on:contextmenu={(e) => dispatch('contextmenu', e.detail)}
        />
     </div>
     
     {#if isExpanded}
        <section 
            use:dndzone={{ items: children, dropTargetStyle: {} }} 
            onconsider={handleConsider} 
            onfinalize={handleFinalize}
            class="nested-zone"
        >
            {#each children as child (child.id)}
                <div class="draggable-child">
                    <svelte:self
                        task={child}
                        {childrenMap}
                        {projects}
                        level={level + 1}
                        isSelectedFn={isSelectedFn}
                        isSelected={false}
                        {onToggleSelect}
                        on:toggle={handleToggle}
                        on:edit={(e) => dispatch('edit', e.detail)}
                        on:contextmenu={(e) => dispatch('contextmenu', e.detail)}
                        on:nestedReorder
                    />
                </div>
            {/each}
        </section>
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
        gap: 0;
        padding: 0;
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
    .nested-zone {
        min-height: 0;
        padding: 0;
        margin-left: 24px;
    }
</style>
