<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import type { TodoItem, Project } from '../../lib/types';
  import TaskNode from './TaskNode.svelte';
  import { dndzone, type DndEvent } from 'svelte-dnd-action';

  const dispatch = createEventDispatcher();
  
  let { 
      tasks = [], 
      projects = [], 
      groupByDate = false,
      isSelected = (taskId: string) => false,
      onToggleSelect = (taskId: string) => {}
  } = $props<{
      tasks: TodoItem[],
      projects: Project[],
      groupByDate?: boolean,
      isSelected?: (taskId: string) => boolean,
      onToggleSelect?: (taskId: string) => void
  }>();
  
  function getProjectName(projectId?: string) {
      if (!projectId || projectId === 'inbox') return undefined;
      return projects.find(p => p.id === projectId)?.name;
  }

  let childrenMap = $derived.by(() => {
      const map = new Map<string, TodoItem[]>();
      for (const t of tasks) {
          if (t.parentId) {
              if (!map.has(t.parentId)) map.set(t.parentId, []);
              map.get(t.parentId)!.push(t);
          }
      }
      return map;
  });

  let rootTasks = $state<TodoItem[]>([]);
  $effect(() => {
      rootTasks = tasks.filter(t => !t.parentId).sort((a,b) => a.kanbanOrder - b.kanbanOrder);
  });

  function handleConsiderRoot(e: CustomEvent<DndEvent<TodoItem>>) {
      rootTasks = e.detail.items;
  }

  function handleFinalizeRoot(e: CustomEvent<DndEvent<TodoItem>>) {
      rootTasks = e.detail.items;
      dispatch('nestedReorder', { parentId: undefined, items: rootTasks });
  }

  // Group tasks by relative date, but only consider ROOT tasks (no parentId)
  let groupedTasks = $derived.by(() => {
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

      // Only root tasks go into groups. Subtasks are rendered inside their parent's TaskNode
      const rootTasks = tasks.filter(t => !t.parentId);

      for (const t of rootTasks) {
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
    {:else if groupByDate}
        <!-- Date-bucketed view (opt-in) -->
        <div class="groups-container">
            {#each groupedTasks as group}
                <div class="task-group">
                    {#if group.title}
                        <h3 class="group-header" style="color: {group.color}">
                            {group.title} <span class="group-count">{group.tasks.length}</span>
                        </h3>
                    {/if}
                    <div class="group-tasks">
                        {#each group.tasks as task (task.id)}
                            <TaskNode
                                {task}
                                {childrenMap}
                                {projects}
                                level={0}
                                isSelected={isSelected(task.id)}
                                {onToggleSelect}
                                on:toggle={(e) => dispatch('toggle', e.detail)}
                                on:edit={(e) => dispatch('edit', e.detail)}
                                on:contextmenu={(e) => dispatch('contextmenu', e.detail)}
                                on:nestedReorder={(e) => dispatch('nestedReorder', e.detail)}
                                on:reparent={(e) => dispatch('reparent', e.detail)}
                            />
                        {/each}
                    </div>
                </div>
            {/each}
        </div>
    {:else}
        <!-- Flat view (default) -->
        <div class="group-tasks flat" 
             use:dndzone={{ items: rootTasks, dropTargetStyle: {} }} 
             onconsider={handleConsiderRoot} 
             onfinalize={handleFinalizeRoot}>
            {#each rootTasks as task (task.id)}
                <div class="draggable-root-item">
                    <TaskNode
                        {task}
                        {childrenMap}
                        {projects}
                        level={0}
                        isSelected={isSelected(task.id)}
                        {onToggleSelect}
                        on:toggle={(e) => dispatch('toggle', e.detail)}
                        on:edit={(e) => dispatch('edit', e.detail)}
                        on:contextmenu={(e) => dispatch('contextmenu', e.detail)}
                        on:nestedReorder={(e) => dispatch('nestedReorder', e.detail)}
                        on:reparent={(e) => dispatch('reparent', e.detail)}
                    />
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
    }
    
    .group-header {
        font-size: var(--font-size-base);
        font-weight: 600;
        margin: 0;
        padding: 8px var(--spacing-lg);
        border-bottom: 1px solid var(--color-divider);
        display: flex;
        align-items: center;
        gap: 8px;
        background: var(--color-bg-sidebar);
    }
    
    :root[data-theme="retro98"] .group-header {
        border-bottom: var(--border-inset);
        background: #c0c0c0;
        color: black !important;
        font-family: var(--font-family-system);
        text-transform: uppercase;
        font-size: 11px;
    }
    
    .group-count {
        font-size: var(--font-size-xs);
        color: var(--color-text-secondary);
        font-weight: normal;
    }

    .group-tasks {
        padding: 0 var(--spacing-lg);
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
