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
</script>

<div class="upcoming-view">
    {#each dateGroups as group (group.dateStr)}
        <div class="date-group">
            <h3 class="group-header">{group.label} <span class="count">{group.tasks.length}</span></h3>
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
