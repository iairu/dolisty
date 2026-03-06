<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import type { TodoItem, Project } from '../../lib/types';
  import TaskItem from '../Task/TaskItem.svelte';

  const dispatch = createEventDispatcher();
  
  let { tasks = [], projects = [] } = $props<{ tasks: TodoItem[], projects: Project[] }>();
  
  // Group by date
  let dateGroups = $derived.by(() => {
      const groups: { dateStr: string, label: string, tasks: TodoItem[] }[] = [];
      const map = new Map<string, TodoItem[]>();
      
      const today = new Date();
      today.setHours(0,0,0,0);
      
      const tomorrow = new Date(today);
      tomorrow.setDate(tomorrow.getDate() + 1);
      
      tasks.forEach(t => {
          if (!t.dueDate) return; // Should be filtered out by App logic, but safety first
          const d = new Date(t.dueDate);
          d.setHours(0,0,0,0);
          const key = d.toISOString(); // Use ISO for map key
          
          if (!map.has(key)) map.set(key, []);
          map.get(key)!.push(t);
      });
      
      // Sort keys
      const sortedKeys = Array.from(map.keys()).sort();
      
      sortedKeys.forEach(key => {
          const d = new Date(key);
          let label = d.toLocaleDateString(undefined, { weekday: 'long', month: 'long', day: 'numeric' });
          if (d.getTime() === today.getTime()) label = "Today";
          else if (d.getTime() === tomorrow.getTime()) label = "Tomorrow";
          
          groups.push({ dateStr: key, label, tasks: map.get(key)! });
      });
      
      return groups;
  });
  
  function getProjectName(projectId?: string) {
      if (!projectId || projectId === 'inbox') return undefined;
      return projects.find(p => p.id === projectId)?.name;
  }

  let draggingTaskId = $state<string | null>(null);
  let dragOverTaskId = $state<string | null>(null);

  function getTask(id: string): TodoItem | undefined {
      for (const t of tasks) {
          if (t.id === id) return t;
      }
      return undefined;
  }

  function handleDragStart(e: DragEvent, task: TodoItem) {
      if (!e.dataTransfer) return;
      draggingTaskId = task.id;
      e.dataTransfer.effectAllowed = 'move';
      e.dataTransfer.setData('text/plain', task.id);
  }

  function handleDragOver(e: DragEvent, taskId: string) {
      e.preventDefault();
      dragOverTaskId = taskId;
  }

  function handleDragEnd() {
      draggingTaskId = null;
      dragOverTaskId = null;
  }

  function handleTaskDrop(e: DragEvent, targetTask: TodoItem) {
      e.preventDefault();
      e.stopPropagation();
      
      if (!draggingTaskId || draggingTaskId === targetTask.id) return;
      
      const draggedTask = getTask(draggingTaskId);
      if (!draggedTask) return;
      
      dispatch('reorderTask', {
          dragged: draggedTask,
          target: targetTask,
          position: 'after'
      });
      
      handleDragEnd();
  }
</script>

<div class="upcoming-view">
    {#each dateGroups as group (group.dateStr)}
        <div class="date-group">
            <h3 class="group-header">{group.label} <span class="count">{group.tasks.length}</span></h3>
            <div class="group-list">
                {#each group.tasks as task (task.id)}
                     <!-- svelte-ignore a11y_no_static_element_interactions -->
                     <div 
                         class="draggable-wrapper"
                         class:is-dragging={draggingTaskId === task.id}
                         class:drag-over={dragOverTaskId === task.id}
                         draggable="true"
                         ondragstart={(e) => handleDragStart(e, task)}
                         ondragend={handleDragEnd}
                         ondrop={(e) => handleTaskDrop(e, task)}
                         ondragover={(e) => handleDragOver(e, task.id)}
                     >
                         <TaskItem 
                            {task} 
                            projectName={getProjectName(task.projectId)}
                            on:toggle={(e) => dispatch('toggle', e.detail)}
                            on:edit={(e) => dispatch('edit', e.detail)}
                            on:contextmenu={(e) => dispatch('contextmenu', e.detail)}
                        />
                     </div>
                {/each}
            </div>
        </div>
    {/each}
    {#if dateGroups.length === 0}
        <div class="empty-state">No upcoming tasks</div>
    {/if}
</div>

<style>
    .upcoming-view {
        flex: 1;
        overflow-y: auto;
        padding: 0 var(--spacing-md);
        padding-bottom: 80px;
    }
    
    .date-group {
        margin-bottom: var(--spacing-lg);
    }
    
    .group-header {
        font-size: 14px;
        font-weight: 600;
        color: var(--color-text-primary);
        border-bottom: 1px solid var(--color-divider);
        padding: 8px var(--spacing-md);
        margin-bottom: 8px;
        display: flex;
        gap: 8px;
        align-items: center;
        background: var(--color-bg-sidebar);
    }
    
    :root[data-theme="retro98"] .group-header {
        border-bottom: var(--border-inset);
        background: #c0c0c0;
        text-transform: uppercase;
        font-size: 11px;
    }
    
    :root[data-theme="retro98"] .upcoming-view {
        padding: 0;
    }
    
    .count {
        font-size: 11px;
        color: var(--color-text-secondary);
        font-weight: normal;
        background: var(--color-bg-hover);
        padding: 1px 6px;
        border-radius: var(--button-radius);
        border: var(--button-border);
    }
    :root[data-theme="retro98"] .count {
        border: var(--border-inset);
        background: white;
        border-radius: 0;
    }
    
    .empty-state {
        text-align: center;
        margin-top: 40px;
        color: var(--color-text-secondary);
    }
    
    .draggable-wrapper {
        transition: opacity 0.2s, transform 0.2s;
    }

    .draggable-wrapper.is-dragging {
        opacity: 0.4;
        transform: scale(0.98);
        z-index: 10;
    }

    .draggable-wrapper.drag-over {
        border-bottom: 2px solid var(--color-primary);
        padding-bottom: 2px;
        margin-bottom: -4px;
    }
</style>
