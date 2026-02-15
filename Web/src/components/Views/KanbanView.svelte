<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import type { TodoItem, Section } from '../../lib/types';
  import TaskItem from '../Task/TaskItem.svelte';

  const dispatch = createEventDispatcher();
  
  let { tasks = [], sections = [] } = $props<{ tasks: TodoItem[], sections: Section[] }>();
  
  // Derived columns
  // 1. Unsectioned
  // 2. Sections in order
  let columns = $derived.by(() => {
      const cols: { id: string, title: string, tasks: TodoItem[] }[] = [];
      
      // Unsectioned
      const unsectioned = tasks.filter(t => !t.sectionId);
      if (unsectioned.length > 0 || sections.length === 0) {
          cols.push({ id: 'undefined', title: 'No Section', tasks: unsectioned });
      }
      
      // Sections
      // Sort sections by order? Assuming sections array is ordered or has 'order' field.
      // Type 'Section' has 'order'.
      const sortedSections = [...sections].sort((a,b) => a.order - b.order);
      
      sortedSections.forEach(s => {
          const sectionTasks = tasks.filter(t => t.sectionId === s.id);
          cols.push({ id: s.id, title: s.name, tasks: sectionTasks });
      });
      
      return cols;
  });
</script>

<div class="kanban-view">
    <div class="board">
        {#each columns as col (col.id)}
            <div class="column">
                <div class="column-header">
                    <span class="column-title">{col.title}</span>
                    <span class="count">{col.tasks.length}</span>
                </div>
                <div class="column-content">
                    {#each col.tasks as task (task.id)}
                        <TaskItem 
                            {task} 
                            on:toggle={(e) => dispatch('toggle', e.detail)}
                            on:edit={(e) => dispatch('edit', e.detail)}
                            on:contextmenu={(e) => dispatch('contextmenu', e.detail)}
                        />
                    {/each}
                    <button class="add-task-ghost">
                        + Add Task
                    </button>
                </div>
            </div>
        {/each}
        
        <!-- Add Section Button? -->
        <div class="column add-section-column">
             <button class="add-section-btn">+ Add Section</button>
        </div>
    </div>
</div>

<style>
    .kanban-view {
        flex: 1;
        overflow-x: auto;
        overflow-y: hidden;
        height: 100%;
        padding: 0 var(--spacing-md);
    }
    
    .board {
        display: flex;
        height: 100%;
        gap: var(--spacing-md);
        padding-bottom: var(--spacing-sm);
    }
    
    .column {
        min-width: 280px;
        max-width: 280px;
        display: flex;
        flex-direction: column;
        height: 100%;
        /* background: var(--color-bg-sidebar); rounded? */
    }
    
    .column-header {
        padding: var(--spacing-sm) 0;
        font-weight: 600;
        display: flex;
        justify-content: space-between;
        color: var(--color-text-primary);
        border-bottom: 2px solid transparent; /* Highlight on drag? */
    }
    
    .count {
        color: var(--color-text-secondary);
        font-size: 12px;
    }
    
    .column-content {
        flex: 1;
        overflow-y: auto;
        padding-right: 4px; /* Scrollbar space */
        display: flex;
        flex-direction: column;
        gap: 8px; /* Gap between cards */
    }
    
    .add-task-ghost {
        margin-top: 8px;
        text-align: left;
        background: none;
        border: none;
        color: var(--color-text-secondary);
        cursor: pointer;
        padding: 4px;
        border-radius: 4px;
    }
    .add-task-ghost:hover {
        background: var(--color-bg-hover);
        color: var(--color-primary);
    }
    
    .add-section-column {
        min-width: 100px;
        border: none;
    }
    
    .add-section-btn {
        margin-top: var(--spacing-sm);
        background: none;
        border: none;
        color: var(--color-text-secondary);
        cursor: pointer;
    }
    .add-section-btn:hover {
        color: var(--color-primary);
    }
</style>
