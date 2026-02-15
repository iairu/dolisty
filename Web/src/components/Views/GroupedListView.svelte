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
</script>

<div class="grouped-view">
    {#each groups as group (group.name)}
        <div class="group-section">
            <h3 class="group-header">{group.name} <span class="count">{group.tasks.length}</span></h3>
            <div class="group-list">
                {#each group.tasks as task (task.id)}
                     <TaskItem 
                        {task} 
                        projectName={getProjectName(task.projectId)}
                        on:toggle={(e) => dispatch('toggle', e.detail)}
                        on:edit={(e) => dispatch('edit', e.detail)}
                        on:contextmenu={(e) => dispatch('contextmenu', e.detail)}
                    />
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
</style>
