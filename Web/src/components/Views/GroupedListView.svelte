<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import type { TodoItem, Project } from '../../lib/types';
  import TaskItem from '../Task/TaskItem.svelte';

  const dispatch = createEventDispatcher();
  
  // Received pre-grouped data from App.svelte
  let { groups = [], projects = [] } = $props<{ groups: { name: string, tasks: TodoItem[] }[], projects: Project[] }>();
  
  function getProjectName(projectId?: string) {
      if (!projectId || projectId === 'inbox') return undefined;
      return projects.find(p => p.id === projectId)?.name;
  }

  let draggingTaskId = $state<string | null>(null);
  let dragOverTaskId = $state<string | null>(null);

  function getTask(id: string): TodoItem | undefined {
      for (const g of groups) {
          const t = g.tasks.find(t => t.id === id);
          if (t) return t;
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

<div class="grouped-view">
    {#each groups as group (group.name)}
        <div class="group-section">
            <h3 class="group-header">{group.name} <span class="count">{group.tasks.length}</span></h3>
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
     {#if groups.length === 0}
        <div class="empty-state">No tasks in current view</div>
    {/if}
</div>

<style>
    .grouped-view {
        flex: 1;
        overflow-y: auto;
        padding: 0 var(--spacing-md);
        padding-bottom: 80px;
    }
    
    .group-section {
        margin-bottom: var(--spacing-lg);
    }
    
    .group-header {
        font-size: 14px;
        font-weight: 600;
        color: var(--color-text-primary);
        border-bottom: 1px solid var(--color-divider);
        padding-bottom: 4px;
        margin-bottom: 8px;
        display: flex;
        gap: 8px;
        align-items: center;
    }
    
    .count {
        font-size: 11px;
        color: var(--color-text-secondary);
        font-weight: normal;
        background: var(--color-bg-sidebar);
        padding: 1px 6px;
        border-radius: 10px;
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
