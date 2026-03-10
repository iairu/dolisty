<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import type { TodoItem, Project, Section } from '../../lib/types';
  import TaskNode from './TaskNode.svelte';

  const dispatch = createEventDispatcher();

  // Received pre-grouped data from App.svelte
  let {
      groups = [],
      projects = [],
      tasks = [],
      sections = [],
      isSelected = (taskId: string) => false,
      onToggleSelect = (taskId: string) => {},
      isGroupedBySection = false,
      activeProjectId = null
  } = $props<{
      groups: ({ name: string, tasks: TodoItem[], sectionId?: string | null })[],
      projects: Project[],
      tasks: TodoItem[], // All tasks for children mapping
      sections: Section[],
      isSelected?: (taskId: string) => boolean,
      onToggleSelect?: (taskId: string) => void,
      isGroupedBySection?: boolean,
      activeProjectId?: string | null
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

  // Pre-compute root tasks for each group to avoid repeated filtering
  let groupRootTasks = $derived.by(() => {
      const map = new Map<string, TodoItem[]>();
      for (const group of groups) {
          const key = group.sectionId !== null ? group.sectionId : group.name;
          map.set(key, group.tasks.filter(t => !t.parentId));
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
  let addingTaskToSectionId = $state<string | null>(null);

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

  function openSectionInputAtEnd() {
      addingSectionAfterGroup = '___END___';
      newSectionName = '';
      setTimeout(() => {
          const input = document.getElementById('new-section-input-end');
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
          projectId: activeProjectId === 'inbox' || activeProjectId === 'today' || activeProjectId === 'upcoming' ? null : activeProjectId,
          sortOrder: currentIndex + 1,
          updatedAt: new Date()
      };
      dispatch('addSection', newSection);
      addingSectionAfterGroup = null;
      newSectionName = '';
  }

  function addSectionAtEnd() {
      if (!newSectionName.trim()) {
          addingSectionAfterGroup = null;
          return;
      }

      const newSection: Section = {
          id: crypto.randomUUID(),
          name: newSectionName.trim(),
          projectId: activeProjectId === 'inbox' || activeProjectId === 'today' || activeProjectId === 'upcoming' ? null : activeProjectId,
          sortOrder: groups.length,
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

  function openTaskInput(sectionId: string | null) {
      // Use a special key for "No Section" to avoid null comparison issues
      const key = sectionId !== null ? sectionId : '__no_section__';
      addingTaskToSectionId = key;
      setTimeout(() => {
          const input = document.getElementById(`new-task-input-${key}`);
          if (input) (input as HTMLInputElement).focus();
      }, 0);
  }

  function cancelTaskInput() {
      addingTaskToSectionId = null;
  }
</script>

<div class="grouped-view">
    {#each groups as group (group.sectionId || group.name)}
        <div class="group-section">
            <div class="group-header-wrapper">
                <h3 class="group-header">
                    <span class="header-left">
                        {group.name} <span class="count">{group.tasks.length}</span>
                    </span>
                    {#if group.sectionId !== null && group.sectionId !== undefined}
                        <button
                            class="delete-section-btn"
                            onclick={() => dispatch('deleteSection', { id: group.sectionId })}
                            title="Delete section"
                        >
                            🗑️
                        </button>
                    {/if}
                </h3>
            </div>
            
            <div class="group-list">
                {#each groupRootTasks.get(group.sectionId !== null ? group.sectionId : group.name) || [] as task (task.id)}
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
                            isSelected={isSelected(task.id)}
                            {onToggleSelect}
                            on:toggle={(e) => dispatch('toggle', e.detail)}
                            on:edit={(e) => dispatch('edit', e.detail)}
                            on:contextmenu={(e) => dispatch('contextmenu', e.detail)}
                            on:reorderTask={(e) => dispatch('reorderTask', e.detail)}
                            on:nestedReorder={(e) => dispatch('nestedReorder', e.detail)}
                        />
                     </div>
                {/each}
                {#if (groupRootTasks.get(group.sectionId !== null ? group.sectionId : group.name) || []).length === 0}
                    <div class="empty-section">No tasks in this section</div>
                {/if}
            </div>

            <!-- Add Task input/button for each section -->
            <div class="section-footer">
                {#if addingTaskToSectionId === (group.sectionId !== null ? group.sectionId : '__no_section__')}
                    <input
                        id="new-task-input-{group.sectionId !== null ? group.sectionId : '__no_section__'}"
                        type="text"
                        class="new-task-input"
                        placeholder="Task title"
                        onkeydown={(e) => {
                            if (e.key === 'Enter') {
                                const target = e.currentTarget;
                                if (target.value.trim()) {
                                    dispatch('addTask', { sectionId: group.sectionId === 'undefined' ? undefined : group.sectionId, title: target.value.trim() });
                                    target.value = '';
                                    addingTaskToSectionId = null;
                                }
                            } else if (e.key === 'Escape') {
                                addingTaskToSectionId = null;
                            }
                        }}
                        onblur={() => addingTaskToSectionId = null}
                     />
                {:else}
                    <button class="add-task-inline" onclick={() => openTaskInput(group.sectionId)} title="Add task to this section">
                        <span class="plus-icon">+</span> Add Task
                    </button>
                {/if}
            </div>
        </div>
    {/each}

    <!-- Add Section button at the very end (only when grouped by section) -->
    {#if isGroupedBySection && groups.length > 0}
        {#if addingSectionAfterGroup === '___END___'}
            <div class="add-section-input-container">
                <input
                    id="new-section-input-end"
                    type="text"
                    bind:value={newSectionName}
                    placeholder="Section name"
                    class="section-name-input"
                    onkeydown={(e) => {
                        if (e.key === 'Enter') addSectionAtEnd();
                        else if (e.key === 'Escape') cancelSectionInput();
                    }}
                    onblur={() => cancelSectionInput()}
                />
                <div class="section-input-actions">
                    <button class="btn-icon small confirm-btn" onclick={() => addSectionAtEnd()} title="Create section">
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
            <button class="add-section-at-end" onclick={() => openSectionInputAtEnd()} title="Add section at the end">
                <span class="plus-icon">+</span> Add Section
            </button>
        {/if}
    {/if}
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

    .group-header-wrapper {
        display: flex;
        align-items: center;
        justify-content: space-between;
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
        justify-content: space-between;
        width: 100%;
    }

    .header-left {
        display: flex;
        align-items: center;
        gap: 8px;
    }

    .delete-section-btn {
        background: transparent;
        border: none;
        padding: 4px 8px;
        cursor: pointer;
        border-radius: 4px;
        font-size: 16px;
        transition: all 0.15s;
        opacity: 0.6;
        flex-shrink: 0;
    }

    .delete-section-btn:hover {
        background: var(--color-bg-hover);
        opacity: 1;
        transform: scale(1.1);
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

    .add-task-inline {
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

    .add-task-inline:hover {
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
        opacity: 1;
        border-color: var(--color-primary);
    }

    .section-footer {
        margin-top: 8px;
    }

    .new-task-input {
        width: 100%;
        padding: 8px 12px;
        border: 1px solid var(--color-border);
        border-radius: var(--button-radius);
        background: var(--color-bg-base);
        color: var(--color-text-primary);
        font-size: var(--font-size-sm);
    }

    .new-task-input:focus {
        outline: none;
        border-color: var(--color-primary);
    }

    .add-section-at-end {
        margin-top: var(--spacing-lg);
        margin-bottom: var(--spacing-lg);
        text-align: left;
        background: transparent;
        border: 1px dashed var(--color-divider);
        color: var(--color-text-secondary);
        cursor: pointer;
        padding: 10px 16px;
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

    .add-section-at-end:hover {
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

    .delete-section-btn {
        background: transparent;
        border: none;
        padding: 4px;
        cursor: pointer;
        color: var(--color-text-secondary);
        border-radius: 4px;
        display: flex;
        align-items: center;
        justify-content: center;
        transition: all 0.15s;
        margin-left: auto;
    }

    .delete-section-btn:hover {
        background: var(--color-bg-hover);
        opacity: 1;
        transform: scale(1.1);
    }

    .empty-section {
        padding: 16px;
        text-align: center;
        color: var(--color-text-secondary);
        font-size: var(--font-size-sm);
        font-style: italic;
        border: 1px dashed var(--color-divider);
        border-radius: var(--button-radius);
        margin: 8px 0;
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
