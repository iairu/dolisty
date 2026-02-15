<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import type { TodoItem, Project } from '../../lib/types';
  import TaskItem from '../Task/TaskItem.svelte';

  const dispatch = createEventDispatcher();
  
  let { tasks = [], projects = [] } = $props<{ tasks: TodoItem[], projects: Project[] }>();
  
  function getProjectName(projectId?: string) {
      if (!projectId || projectId === 'inbox') return undefined; // Inbox usually doesn't show tag in list unless mixed?
      return projects.find(p => p.id === projectId)?.name;
  }

  function handleDragStart(e: DragEvent, task: TodoItem) {
      if (!e.dataTransfer) return;
      e.dataTransfer.setData('text/plain', task.id);
      e.dataTransfer.effectAllowed = 'move';
  }

  function handleTaskDrop(e: DragEvent, targetTask: TodoItem) {
      e.preventDefault();
      e.stopPropagation();
      const taskId = e.dataTransfer?.getData('text/plain');
      if (!taskId || taskId === targetTask.id) return;
      
      const rect = (e.currentTarget as HTMLElement).getBoundingClientRect();
      const midY = rect.top + rect.height / 2;
      const position = e.clientY < midY ? 'before' : 'after';
      
      dispatch('reorderTask', { taskId, targetId: targetTask.id, position });
  }
</script>

<div class="list-view">
    {#if tasks.length === 0}
        <div class="empty-state">No tasks to show</div>
    {:else}
        {#each tasks as task (task.id)}
            <!-- svelte-ignore a11y_no_static_element_interactions -->
            <div 
                class="draggable-wrapper"
                draggable="true"
                ondragstart={(e) => handleDragStart(e, task)}
                ondrop={(e) => handleTaskDrop(e, task)}
                ondragover={(e) => e.preventDefault()}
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
    {/if}
</div>

<style>
    .list-view {
        flex: 1;
        overflow-y: auto;
        padding: 0 var(--spacing-md);
        padding-bottom: 80px; /* Space for input / FAB */
    }
    
    .empty-state {
        color: var(--color-text-secondary);
        text-align: center;
        margin-top: 40px;
        font-size: 14px;
        opacity: 0.6;
    }
</style>
