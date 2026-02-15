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
</script>

<div class="list-view">
    {#if tasks.length === 0}
        <div class="empty-state">No tasks to show</div>
    {:else}
        {#each tasks as task (task.id)}
            <TaskItem 
                {task} 
                projectName={getProjectName(task.projectId)}
                on:toggle={(e) => dispatch('toggle', e.detail)}
                on:edit={(e) => dispatch('edit', e.detail)}
                on:contextmenu={(e) => dispatch('contextmenu', e.detail)}
            />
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
