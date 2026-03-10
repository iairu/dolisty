<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import type { TodoItem, Project, Section } from '../../lib/types';
  import TaskNode from './TaskNode.svelte';

  const dispatch = createEventDispatcher();

  // Received pre-grouped data from App.svelte
  let { groups = [], projects = [], tasks = [], sections = [] } = $props<{
      groups: { name: string, tasks: TodoItem[] }[],
      projects: Project[],
      tasks: TodoItem[], // All tasks for children mapping
      sections: Section[]
  }>();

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

  function getProjectName(projectId?: string) {
      if (!projectId || projectId === 'inbox') return undefined;
      return projects.find(p => p.id === projectId)?.name;
  }

  let draggingTaskId = $state<string | null>(null);
  let dragOverTaskId = $state<string | null>(null);
  let addingSectionAfterGroup = $state<string | null>(null);
  let newSectionName = $state('');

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

      dispatch('reorderTask', {
          taskId: draggingTaskId,
          targetId: targetTask.id,
          position: 'after'
      });

      handleDragEnd();
  }

  function openSectionInput(groupName: string) {
      addingSectionAfterGroup = groupName;
      newSectionName = '';
      setTimeout(() => {
          const input = document.getElementById(`new-section-input-${groupName}`);
          if (input) (input as HTMLInputElement).focus();
      }, 0);
  }

  function addSection(groupName: string) {
      if (!newSectionName.trim()) {
          addingSectionAfterGroup = null;
          return;
      }

      const currentIndex = groups.findIndex(g => g.name === groupName);
      const newSection: Section = {
          id: crypto.randomUUID(),
          name: newSectionName.trim(),
          projectId: tasks[0]?.projectId || '',
          sortOrder: currentIndex + 1,
          updatedAt: new Date()
      };
      dispatch('addSection', newSection);
      addingSectionAfterGroup = null;
      newSectionName = '';
  }

  function cancelSectionInput() {
      addingSectionAfterGroup = null;
      newSectionName = '';
  }
</script>

<div class="grouped-view">
    {#each groups as group (group.name)}
        <div class="group-section">
            <h3 class="group-header">{group.name} <span class="count">{group.tasks.length}</span></h3>
            <div class="group-list">
                {#each group.tasks.filter(t => !t.parentId) as task (task.id)}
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
                         <TaskNode
                            {task}
                            {childrenMap}
                            {projects}
                            level={0}
                            on:toggle={(e) => dispatch('toggle', e.detail)}
                            on:edit={(e) => dispatch('edit', e.detail)}
                            on:contextmenu={(e) => dispatch('contextmenu', e.detail)}
                            on:reorderTask={(e) => dispatch('reorderTask', e.detail)}
                            on:nestedReorder={(e) => dispatch('nestedReorder', e.detail)}
                        />
                     </div>
                {/each}
            </div>
            
            {#if addingSectionAfterGroup === group.name}
                <div class="add-section-input-container">
                    <input
                        id="new-section-input-{group.name}"
                        type="text"
                        bind:value={newSectionName}
                        placeholder="Section name"
                        class="section-name-input"
                        onkeydown={(e) => {
                            if (e.key === 'Enter') addSection(group.name);
                            else if (e.key === 'Escape') cancelSectionInput();
                        }}
                    />
                    <div class="section-input-actions">
                        <button class="btn-icon small confirm-btn" onclick={() => addSection(group.name)} title="Create section">
                            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <polyline points="20,6 9,17 4,12"></polyline>
                            </svg>
                        </button>
                        <button class="btn-icon small cancel-btn" onclick={cancelSectionInput} title="Cancel">
                            <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <line x1="18" y1="6" x2="6" y2="18"></line>
                                <line x1="6" y1="6" x2="18" y2="18"></line>
                            </svg>
                        </button>
                    </div>
                </div>
            {:else}
                <button class="add-section-inline" onclick={() => openSectionInput(group.name)} title="Add section after this one">
                    <span class="plus-icon">+</span> Add Section
                </button>
            {/if}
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

    .add-section-inline {
        margin-top: 8px;
        text-align: left;
        background: transparent;
        border: 1px dashed var(--color-divider);
        color: var(--color-text-secondary);
        cursor: pointer;
        padding: 8px 12px;
        border-radius: var(--button-radius);
        font-size: var(--font-size-sm);
        font-weight: 500;
        display: flex;
        align-items: center;
        gap: 8px;
        transition: all 0.2s;
        opacity: 0.7;
        width: 100%;
    }

    .add-section-inline:hover {
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
        opacity: 1;
        border-color: var(--color-primary);
    }

    .add-section-input-container {
        margin-top: 8px;
        display: flex;
        align-items: center;
        gap: 8px;
        padding: 8px;
        background: var(--color-bg-sidebar);
        border: 1px solid var(--color-primary);
        border-radius: var(--button-radius);
    }

    .section-name-input {
        flex: 1;
        padding: 6px 10px;
        border: 1px solid var(--color-border);
        border-radius: 6px;
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: var(--font-size-sm);
    }

    .section-name-input:focus {
        outline: none;
        border-color: var(--color-primary);
    }

    .section-input-actions {
        display: flex;
        gap: 4px;
    }

    .btn-icon.small {
        padding: 4px;
        border: 1px solid var(--color-border);
        border-radius: 4px;
        background: var(--button-bg);
        color: var(--button-text);
        cursor: pointer;
        display: flex;
        align-items: center;
        justify-content: center;
        transition: all 0.15s;
    }

    .btn-icon.small:hover {
        background: var(--color-bg-hover);
    }

    .confirm-btn {
        border-color: var(--color-primary);
        color: var(--color-primary);
    }

    .confirm-btn:hover {
        background: color-mix(in srgb, var(--color-primary) 15%, transparent);
    }

    .cancel-btn {
        color: var(--color-text-secondary);
    }

    .cancel-btn:hover {
        background: var(--color-bg-hover);
        color: var(--color-priority-1);
    }

    .plus-icon {
        color: var(--color-primary);
        font-size: var(--font-size-lg);
        font-weight: 300;
    }

    :root[data-theme="retro98"] .add-section-inline {
        border: 1px dashed black;
        border-radius: 0;
        background: transparent;
        color: black;
    }
</style>
