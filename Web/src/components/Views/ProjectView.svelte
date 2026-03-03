<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import type { TodoItem, Project, Section } from '../../lib/types';
  import TaskNode from './TaskNode.svelte';

  const dispatch = createEventDispatcher();
  
  let { 
      tasks = [], 
      projects = [], 
      sections = [],
      activeProject 
  } = $props<{ 
      tasks: TodoItem[], 
      projects: Project[], 
      sections: Section[],
      activeProject: Project 
  }>();

  // Root task filtering (subtasks are handled by TaskNode)
  let rootTasks = $derived(tasks.filter(t => !t.parentId));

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

  // Group root tasks by their sectionId
  let sectionGroups = $derived.by(() => {
      const groups: { id: string, name: string, tasks: TodoItem[] }[] = [];
      
      const unsectioned = rootTasks.filter(t => !t.sectionId);
      if (unsectioned.length > 0 || sections.length === 0) {
          groups.push({ id: 'undefined', name: 'No Section', tasks: unsectioned });
      }

      const projSections = sections.filter(s => s.projectId === activeProject.id).sort((a,b) => a.sortOrder - b.sortOrder);

      projSections.forEach(s => {
          groups.push({
              id: s.id,
              name: s.name,
              tasks: rootTasks.filter(t => t.sectionId === s.id)
          });
      });

      return groups;
  });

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

  function handleSectionDrop(e: DragEvent, sectionId: string) {
      e.preventDefault();
      const taskId = e.dataTransfer?.getData('text/plain');
      if (taskId) {
           dispatch('moveTask', { taskId, sectionId: sectionId === 'undefined' ? undefined : sectionId });
      }
  }

  let addingToSectionId = $state<string | null>(null);

</script>

<div class="project-view">
    {#if sectionGroups.length === 0}
        <div class="empty-state">
            <div class="empty-illustration">☕</div>
            <div class="empty-title">Project is empty</div>
            <div class="empty-subtitle">Start by adding some tasks!</div>
        </div>
    {:else}
        <div class="sections-container">
            {#each sectionGroups as group (group.id)}
                <!-- svelte-ignore a11y_no_static_element_interactions -->
                <div 
                    class="section-group"
                    ondragover={(e) => e.preventDefault()}
                    ondrop={(e) => handleSectionDrop(e, group.id)}
                >
                    <div class="section-header">
                        <h3 class="section-title">{group.name}</h3>
                        <span class="count">{group.tasks.length}</span>
                    </div>

                    <div class="section-tasks">
                        {#each group.tasks as task (task.id)}
                            <div 
                                class="draggable-wrapper"
                                draggable="true"
                                ondragstart={(e) => handleDragStart(e, task)}
                                ondrop={(e) => handleTaskDrop(e, task)}
                                ondragover={(e) => e.preventDefault()}
                            >
                                <TaskNode 
                                    {task} 
                                    {childrenMap} 
                                    {projects}
                                    level={0}
                                    on:toggle={(e) => dispatch('toggle', e.detail)}
                                    on:edit={(e) => dispatch('edit', e.detail)}
                                    on:contextmenu={(e) => dispatch('contextmenu', e.detail)}
                                    on:nestedReorder={(e) => dispatch('nestedReorder', e.detail)}
                                />
                            </div>
                        {/each}
                    </div>

                    <div class="section-footer">
                        {#if addingToSectionId === group.id}
                            <input 
                                id="new-task-input-{group.id}"
                                type="text"
                                class="new-task-input"
                                placeholder="Task title"
                                onkeydown={(e) => {
                                    if (e.key === 'Enter') {
                                        const target = e.currentTarget;
                                        if (target.value.trim()) {
                                            dispatch('addTask', { sectionId: group.id === 'undefined' ? undefined : group.id, title: target.value.trim() });
                                            target.value = ''; 
                                            addingToSectionId = null; 
                                        }
                                    } else if (e.key === 'Escape') {
                                        addingToSectionId = null;
                                    }
                                }}
                                onblur={() => addingToSectionId = null}
                             />
                        {:else}
                             <button class="add-task-btn" onclick={() => { 
                                 addingToSectionId = group.id; 
                                 setTimeout(() => document.getElementById(`new-task-input-${group.id}`)?.focus(), 0);
                             }}>
                                 <span class="plus-icon">+</span> Add Task
                             </button>
                        {/if}
                    </div>
                </div>
            {/each}
        </div>
    {/if}

    <div class="add-section-container">
        <button class="add-section-global-btn" onclick={() => dispatch('addSection')}>
            Add Section
        </button>
    </div>
</div>

<style>
    .project-view {
        flex: 1;
        overflow-y: auto;
        padding: 0;
        padding-bottom: 80px; 
    }
    
    .sections-container {
        display: flex;
        flex-direction: column;
        gap: var(--spacing-xl);
        padding-top: var(--spacing-md);
    }
    
    .section-group {
        display: flex;
        flex-direction: column;
    }

    .section-header {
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

    .section-title {
        margin: 0;
        font-size: 16px;
        color: var(--color-text-primary);
    }
    
    .count {
        font-size: var(--font-size-xs);
        color: var(--color-text-secondary);
        font-weight: normal;
        background: var(--color-bg-sidebar);
        padding: 2px 8px;
        border-radius: 12px;
    }

    .section-tasks {
        padding: 0 var(--spacing-md);
        display: flex;
        flex-direction: column;
    }

    .draggable-wrapper {
        border-radius: 4px;
        transition: opacity 0.2s;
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

    .section-footer {
        padding: var(--spacing-sm) var(--spacing-md);
    }

    .add-task-btn {
        background: none;
        border: none;
        color: var(--color-text-secondary);
        cursor: pointer;
        font-size: var(--font-size-sm);
        display: flex;
        align-items: center;
        gap: 8px;
        padding: 4px 0;
        transition: color 0.2s;
    }

    .add-task-btn:hover {
        color: var(--color-primary);
    }

    .plus-icon {
        color: var(--color-primary);
        font-weight: 300;
        font-size: 18px;
    }

    .new-task-input {
        width: 100%;
        padding: 8px;
        border-radius: 4px;
        border: 1px solid var(--color-primary);
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: var(--font-size-sm);
        outline: none;
    }

    .add-section-container {
        padding: var(--spacing-lg) var(--spacing-md);
        display: flex;
        justify-content: center;
    }

    .add-section-global-btn {
        background: none;
        border: 1px dashed var(--color-divider);
        color: var(--color-text-secondary);
        border-radius: 6px;
        padding: 8px 16px;
        cursor: pointer;
        font-weight: 500;
        transition: all 0.2s;
        width: 100%;
        max-width: 400px;
    }

    .add-section-global-btn:hover {
        border-color: var(--color-primary);
        color: var(--color-primary);
    }
</style>
