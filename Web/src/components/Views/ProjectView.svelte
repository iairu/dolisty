<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import type { TodoItem, Project, Section } from '../../lib/types';
  import TaskNode from './TaskNode.svelte';
  import CircularProgress from '../UI/CircularProgress.svelte';
  import { dndzone, type DndEvent } from 'svelte-dnd-action';

  const dispatch = createEventDispatcher();
  
  let { 
      tasks = [], 
      projects = [], 
      sections = [],
      activeProject,
      isSelected = (taskId: string) => false,
      onToggleSelect = (taskId: string) => {}
  } = $props<{ 
      tasks: TodoItem[], 
      projects: Project[], 
      sections: Section[],
      activeProject: Project,
      isSelected?: (taskId: string) => boolean,
      onToggleSelect?: (taskId: string) => void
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

  // Since DnD action requires mutable arrays, we create local state for dragged items
  // Unfortunately runes vs derived doesn't play super well with dndzone mutating arrays directly if they are derived.
  // We'll dispatch a nestedReorder immediately instead of maintaining local mutable copies if possible, or maintain a local map.
  let localGroups = $state<Record<string, TodoItem[]>>({});
  
  $effect(() => {
      // Sync localGroups from sectionGroups whenever tasks change fundamentally,
      // but we have to be careful not to overwrite during a drag.
      // Svelte 5 pattern: if not dragging, sync.
      // Simplification: just derive it but let dndzone temporarily mutate.
      for (const group of sectionGroups) {
          if (!localGroups[group.id] || localGroups[group.id].length !== group.tasks.length) {
              localGroups[group.id] = [...group.tasks];
          }
      }
  });

  function handleDndConsider(e: CustomEvent<DndEvent<TodoItem>>, groupId: string) {
      localGroups[groupId] = e.detail.items;
  }

  function handleDndFinalize(e: CustomEvent<DndEvent<TodoItem>>, groupId: string) {
      localGroups[groupId] = e.detail.items;
      // We are reordering inside a section (which is effectively a parent/container)
      // The parentId for root tasks is undefined, but they belong to a section.
      
      // We can use the nestedReorder event since it just needs parentId and items.
      // Wait, nestedReorder sets `parentId`. If these are root tasks, parentId should be undefined.
      // Easiest is to dispatch a custom event or map it.
      
      // Let's create an event `reorderTasksVector` that takes items and a sectionId
      dispatch('reorderTasksVector', { sectionId: groupId === 'undefined' ? undefined : groupId, items: e.detail.items });
  }

  function handleSectionDrop(e: DragEvent, sectionId: string) {
      e.preventDefault();
      const taskId = e.dataTransfer?.getData('text/plain');
      if (taskId) {
           dispatch('moveTask', { taskId, sectionId: sectionId === 'undefined' ? undefined : sectionId });
      }
  }

  let addingToSectionId = $state<string | null>(null);
  let isAddingSection = $state(false);
  let sectionName = $state('');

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
                        <span class="count">{group.tasks.length} {group.tasks.length === 1 ? 'task' : 'tasks'}</span>
                        
                        {#if group.id !== 'undefined'}
                            <button 
                                class="delete-section-btn" 
                                onclick={() => dispatch('deleteSection', { id: group.id })}
                                title="Remove Section"
                            >
                                🗑️
                            </button>
                        {/if}
                    </div>

                    <section 
                        class="section-tasks"
                        use:dndzone={{ items: localGroups[group.id] || group.tasks, dropTargetStyle: {} }} 
                        onconsider={(e) => handleDndConsider(e, group.id)} 
                        onfinalize={(e) => handleDndFinalize(e, group.id)}
                    >
                        {#each (localGroups[group.id] || group.tasks) as task (task.id)}
                            <div class="draggable-wrapper">
                                 <TaskNode 
                                    {task} 
                                    {childrenMap} 
                                    {projects}
                                    level={0}
                                    isSelectedFn={isSelected}
                                    {onToggleSelect}
                                    on:toggle={(e: any) => dispatch('toggle', e.detail)}
                                    on:edit={(e: any) => dispatch('edit', e.detail)}
                                    on:contextmenu={(e: any) => dispatch('contextmenu', e.detail)}
                                    on:nestedReorder={(e: any) => dispatch('nestedReorder', e.detail)}
                                />
                            </div>
                        {/each}
                    </section>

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
        {#if isAddingSection}
            <input
                id="new-global-section-input"
                type="text"
                class="new-task-input section-input"
                placeholder="Section name"
                bind:value={sectionName}
                onkeydown={(e) => {
                    if (e.key === 'Enter') {
                        const val = sectionName.trim();
                        if (val) {
                            dispatch('addSection', { name: val });
                            isAddingSection = false;
                            sectionName = '';
                        }
                    } else if (e.key === 'Escape') {
                        isAddingSection = false;
                        sectionName = '';
                    }
                }}
                onblur={() => {
                    isAddingSection = false;
                    sectionName = '';
                }}
             />
        {:else}
            <button class="add-section-global-btn" onclick={() => {
                isAddingSection = true;
                sectionName = '';
                setTimeout(() => document.getElementById('new-global-section-input')?.focus(), 0);
            }}>
                Add Section
            </button>
        {/if}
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
        padding: 8px var(--spacing-md);
        border-bottom: 1px solid var(--color-divider);
        display: flex;
        align-items: center;
        gap: 8px;
        background: var(--color-bg-sidebar);
    }
    
    :root[data-theme="retro98"] .section-header {
        border-bottom: var(--border-inset);
        background: #c0c0c0;
        color: black !important;
        font-family: var(--font-family-system);
        text-transform: uppercase;
        font-size: 11px;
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
        background: var(--color-bg-hover);
        padding: 2px 8px;
        border-radius: var(--button-radius);
        border: var(--button-border);
    }
    :root[data-theme="retro98"] .count {
        border: var(--border-inset);
        background: white;
        border-radius: 0;
    }

    .header-progress {
        margin-left: auto;
        display: flex;
        align-items: center;
    }

    .delete-section-btn {
        background: none;
        border: none;
        cursor: pointer;
        font-size: 14px;
        opacity: 0;
        transition: opacity 0.2s, transform 0.2s;
        padding: 4px;
        display: flex;
        align-items: center;
        justify-content: center;
        border-radius: 4px;
    }

    .section-group:hover .delete-section-btn {
        opacity: 0.6;
    }

    .delete-section-btn:hover {
        opacity: 1 !important;
        background: var(--color-bg-hover);
        transform: scale(1.1);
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
        padding: 3px 12px;
        border-radius: 4px;
        border: 1px solid var(--color-primary);
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
        font-size: var(--font-size-sm);
        transition: border-color 0.2s, background-color 0.2s;
    }
    .new-task-input:focus {
        outline: none;
        background-color: var(--color-bg-base);
    }

    .add-section-container {
        padding: var(--spacing-lg) var(--spacing-md);
        display: flex;
        justify-content: center;
    }

    .add-section-global-btn {
        background: var(--color-bg-sidebar);
        border: 1px dashed var(--color-divider);
        color: var(--color-text-secondary);
        border-radius: var(--button-radius);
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
        background: var(--color-bg-hover);
    }

    :root[data-theme="retro98"] .add-section-global-btn {
        border: var(--border-outset);
        background: #c0c0c0;
        color: black;
        border-radius: 0;
    }
    :root[data-theme="retro98"] .add-section-global-btn:active {
        border: var(--border-inset);
    }
    
    .section-input {
        width: 100%;
        max-width: 400px;
        text-align: center;
    }
</style>
