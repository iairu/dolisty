<script lang="ts">
    import { createEventDispatcher } from 'svelte';
    import TaskItem from '../Task/TaskItem.svelte';
    import type { TodoItem, Project, Section } from '../../lib/types';
    import { flip } from 'svelte/animate';

    export let tasks: TodoItem[] = [];
    export let sections: Section[] = []; // We need sections passed down
    
    // If no sections exist, we might just show one column "No Section"
    // or we might grouping by Project if this is a "Look at all projects" view?
    // Usually Kanban is per-project. 

    const dispatch = createEventDispatcher();

    // Group tasks by section
    $: columns = buildColumns(tasks, sections);

    interface KanbanColumn {
        id: string | null; // null for "No Section"
        name: string;
        tasks: TodoItem[];
    }

    function buildColumns(items: TodoItem[], sectionList: Section[]): KanbanColumn[] {
        const cols: KanbanColumn[] = [];
        
        // 1. Create "No Section" column (always first?)
        const noSectionTasks = items.filter(t => !t.sectionId);
        if (noSectionTasks.length > 0 || sectionList.length === 0) {
            cols.push({
                id: null,
                name: 'No Section',
                tasks: noSectionTasks
            });
        }

        // 2. Create columns for each section
        // Sort sections by order
        const sortedSections = [...sectionList].sort((a, b) => a.order - b.order);
        
        sortedSections.forEach(sec => {
            cols.push({
                id: sec.id,
                name: sec.name,
                tasks: items.filter(t => t.sectionId === sec.id)
            });
        });

        return cols;
    }

    // Drag and Drop Logic
    function handleDragStart(event: DragEvent, task: TodoItem) {
        if (!event.dataTransfer) return;
        event.dataTransfer.setData('text/plain', task.id);
        event.dataTransfer.effectAllowed = 'move';
    }

    function handleDragOver(event: DragEvent) {
        event.preventDefault(); // Allow drop
        if (event.dataTransfer) event.dataTransfer.dropEffect = 'move';
    }

    function handleDrop(event: DragEvent, targetSectionId: string | null) {
        event.preventDefault();
        const taskId = event.dataTransfer?.getData('text/plain');
        if (!taskId) return;
        
        // Find task
        const task = tasks.find(t => t.id === taskId);
        if (task && task.sectionId !== targetSectionId) {
            dispatch('update', { ...task, sectionId: targetSectionId });
        }
    }

    function handleToggle(event: CustomEvent<TodoItem>) {
        dispatch('toggle', event.detail);
    }
</script>

<div class="kanban-board">
    {#each columns as column (column.id || 'no-section')}
        <div 
            class="column" 
            on:dragover={handleDragOver}
            on:drop={(e) => handleDrop(e, column.id)}
        >
            <div class="column-header">
                <h3>{column.name}</h3>
                <span class="count">{column.tasks.length}</span>
            </div>
            
            <div class="column-content">
                {#each column.tasks as task (task.id)}
                    <div 
                        class="draggable-task"
                        draggable="true"
                        on:dragstart={(e) => handleDragStart(e, task)}
                        animate:flip={{duration: 200}}
                    >
                        <TaskItem {task} on:toggle={handleToggle} on:edit on:contextmenu />
                    </div>
                {/each}
            </div>
        </div>
    {/each}
</div>

<style>
    .kanban-board {
        display: flex;
        overflow-x: auto;
        height: 100%;
        gap: var(--spacing-md);
        padding: var(--spacing-md);
        align-items: flex-start;
    }

    .column {
        min-width: 280px;
        max-width: 320px;
        background: var(--color-bg-sidebar); /* Slightly diff bg */
        border-radius: 8px;
        display: flex;
        flex-direction: column;
        max-height: 100%;
    }

    .column-header {
        padding: var(--spacing-md);
        display: flex;
        justify-content: space-between;
        align-items: center;
        border-bottom: 1px solid var(--color-divider);
    }

    .column-header h3 {
        margin: 0;
        font-size: var(--font-size-md);
        font-weight: 600;
    }

    .count {
        font-size: 12px;
        color: var(--color-text-secondary);
        background: var(--color-bg-base);
        padding: 2px 6px;
        border-radius: 10px;
    }

    .column-content {
        padding: var(--spacing-sm);
        flex: 1;
        overflow-y: auto;
        display: flex;
        flex-direction: column;
        gap: var(--spacing-sm);
        min-height: 50px; /* Drop target area */
    }

    .draggable-task {
        background: var(--color-bg-base);
        border-radius: 6px;
        box-shadow: 0 1px 3px rgba(0,0,0,0.1);
        padding-left: var(--spacing-xs); /* Offset for TaskItem */
        cursor: grab;
    }
    
    .draggable-task:active {
        cursor: grabbing;
    }
</style>
