<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import type { TodoItem, Project } from '../../lib/types';
  import TaskItem from '../Task/TaskItem.svelte';

  const dispatch = createEventDispatcher();
  
  let { tasks = [], projects = [] } = $props<{ tasks: TodoItem[], projects: Project[] }>();
  
  function getProjectName(projectId?: string) {
      if (!projectId || projectId === 'inbox') return undefined;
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

  // Group tasks by relative date
  let groupedTasks = $derived(() => {
      const groups: Record<string, TodoItem[]> = {
          'Overdue': [],
          'Today': [],
          'Tomorrow': [],
          'Upcoming': [],
          'No Date': []
      };

      const now = new Date();
      now.setHours(0, 0, 0, 0);
      
      const tomorrow = new Date(now);
      tomorrow.setDate(tomorrow.getDate() + 1);

      for (const t of tasks) {
          if (!t.dueDate) {
              groups['No Date'].push(t);
              continue;
          }

          const d = new Date(t.dueDate);
          d.setHours(0, 0, 0, 0);

          if (d < now) {
              groups['Overdue'].push(t);
          } else if (d.getTime() === now.getTime()) {
              groups['Today'].push(t);
          } else if (d.getTime() === tomorrow.getTime()) {
              groups['Tomorrow'].push(t);
          } else {
              groups['Upcoming'].push(t);
          }
      }
      
      // Only return groups that have tasks
      return [
          { title: 'Overdue', tasks: groups['Overdue'], color: 'var(--color-priority-1)' },
          { title: 'Today', tasks: groups['Today'], color: 'var(--color-text-primary)' },
          { title: 'Tomorrow', tasks: groups['Tomorrow'], color: 'var(--color-text-primary)' },
          { title: 'Upcoming', tasks: groups['Upcoming'], color: 'var(--color-text-primary)' },
          { title: '', tasks: groups['No Date'], color: 'var(--color-text-primary)' }
      ].filter(g => g.tasks.length > 0);
  });
</script>

<div class="list-view">
    {#if tasks.length === 0}
        <div class="empty-state">
            <div class="empty-illustration">☕</div>
            <div class="empty-title">You're all done</div>
            <div class="empty-subtitle">Enjoy the rest of your day!</div>
        </div>
    {:else}
        <div class="groups-container">
            {#each groupedTasks() as group}
                <div class="task-group">
                    {#if group.title}
                        <h3 class="group-header" style="color: {group.color}">
                            {group.title} <span class="group-count">{group.tasks.length}</span>
                        </h3>
                    {/if}
                    <div class="group-tasks">
                        {#each group.tasks as task (task.id)}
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
                    </div>
                </div>
            {/each}
        </div>
    {/if}
</div>

<style>
    .list-view {
        flex: 1;
        overflow-y: auto;
        padding: 0;
        padding-bottom: 80px; /* Space for input / FAB */
    }
    
    .groups-container {
        display: flex;
        flex-direction: column;
        gap: var(--spacing-xl);
        padding-top: var(--spacing-md);
    }
    
    .group-header {
        font-size: var(--font-size-base);
        font-weight: 600;
        margin: 0;
        padding: 0 var(--spacing-md);
        padding-bottom: var(--spacing-sm);
        border-bottom: 1px solid var(--color-divider);
        display: flex;
        align-items: center;
        gap: 8px;
    }
    
    .group-count {
        font-size: var(--font-size-xs);
        color: var(--color-text-secondary);
        font-weight: normal;
    }

    .group-tasks {
        padding: 0 var(--spacing-md);
    }

    .empty-state {
        display: flex;
        flex-direction: column;
        align-items: center;
        justify-content: center;
        height: 50vh;
        color: var(--color-text-secondary);
        text-align: center;
    }
    
    .empty-illustration {
        font-size: 48px;
        margin-bottom: var(--spacing-md);
    }
    
    .empty-title {
        font-size: var(--font-size-lg);
        font-weight: 600;
        color: var(--color-text-primary);
        margin-bottom: var(--spacing-xs);
    }
    
    .empty-subtitle {
        font-size: var(--font-size-sm);
        opacity: 0.8;
    }
</style>
