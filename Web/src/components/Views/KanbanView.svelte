<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import type { TodoItem, Section } from '../../lib/types';
  import KanbanTaskCard from './KanbanTaskCard.svelte';

  const dispatch = createEventDispatcher();
  
  let { tasks = [], sections = [] } = $props<{ tasks: TodoItem[], sections: Section[] }>();
  
  let addingToSectionId = $state<string | null>(null);
  let isAddingSection = $state(false);

  let draggingTaskId = $state<string | null>(null);
  let dragOverSectionId = $state<string | null>(null);

  let columnData = $derived.by(() => {
      const cols: { id: string, title: string, tasks: TodoItem[] }[] = [];
      const sectionIds = new Set(sections.map(s => s.id));
      
      // Tasks with no sectionId OR an sectionId that no longer exists → 'No Section'
      const unsectioned = tasks.filter(t => !t.sectionId || !sectionIds.has(t.sectionId));
      if (unsectioned.length > 0 || sections.length === 0) {
          cols.push({ id: 'undefined', title: 'No Section', tasks: unsectioned });
      }
      
      const sortedSections = [...sections].sort((a,b) => (a.sortOrder ?? 0) - (b.sortOrder ?? 0));
      
      sortedSections.forEach(s => {
          const sectionTasks = tasks.filter(t => t.sectionId === s.id);
          cols.push({ id: s.id, title: s.name, tasks: sectionTasks });
      });

      // Child mapping for nested views
      const childrenMap = new Map<string, TodoItem[]>();
      for (const t of tasks) {
          if (t.parentId) {
              if (!childrenMap.has(t.parentId)) childrenMap.set(t.parentId, []);
              childrenMap.get(t.parentId)!.push(t);
          }
      }
      
      return { cols, childrenMap };
  });

  let columns = $derived(columnData.cols);
  let childrenMap = $derived(columnData.childrenMap);

  function handleDragStart(e: DragEvent, task: TodoItem) {
      if (!e.dataTransfer) return;
      e.dataTransfer.setData('text/plain', task.id);
      e.dataTransfer.effectAllowed = 'move';
      
      setTimeout(() => draggingTaskId = task.id, 0); // Hide original immediately
  }

  function handleDragEnd() {
      draggingTaskId = null;
      dragOverSectionId = null;
  }

  function handleDragOver(e: DragEvent, sectionId: string) {
      e.preventDefault();
      dragOverSectionId = sectionId;
  }

  function handleDragLeave(e: DragEvent, sectionId: string) {
      if (dragOverSectionId === sectionId) {
          dragOverSectionId = null;
      }
  }

  function handleColumnDrop(e: DragEvent, sectionId: string) {
      e.preventDefault();
      dragOverSectionId = null;
      const taskId = e.dataTransfer?.getData('text/plain');
      if (taskId) {
          dispatch('moveTask', { taskId, sectionId: sectionId === 'undefined' ? undefined : sectionId });
      }
  }

  function handleTaskDrop(e: DragEvent, targetTask: TodoItem) {
      e.preventDefault();
      e.stopPropagation();
      dragOverSectionId = null;
      const taskId = e.dataTransfer?.getData('text/plain');
      if (!taskId || taskId === targetTask.id) return;
      
      const rect = (e.currentTarget as HTMLElement).getBoundingClientRect();
      const midY = rect.top + rect.height / 2;
      const position = e.clientY < midY ? 'before' : 'after';
      
      dispatch('reorderTask', { taskId, targetId: targetTask.id, position });
  }
</script>

<div class="kanban-view">
    <div class="board">
        {#each columns as col (col.id)}
            <div 
                class="column"
                class:drag-over={dragOverSectionId === col.id}
                role="list"
                ondragover={(e) => handleDragOver(e, col.id)}
                ondragleave={(e) => handleDragLeave(e, col.id)}
                ondrop={(e) => handleColumnDrop(e, col.id)}
            >
                <div class="column-header">
                    <div class="header-left">
                        <span class="column-title">{col.title}</span>
                        <span class="count">{col.tasks.filter(t => !t.parentId).length}</span>
                    </div>
                    {#if col.id !== 'undefined'}
                        <button
                            class="delete-column-btn"
                            onclick={() => dispatch('deleteSection', { id: col.id })}
                            title="Remove Section"
                        >
                            🗑️
                        </button>
                    {/if}
                </div>
                
                <div class="column-content">
                    {#each col.tasks.filter(t => !t.parentId) as task (task.id)}
                        <!-- svelte-ignore a11y_no_static_element_interactions -->
                        <div
                            class="draggable-wrapper"
                            class:is-dragging={draggingTaskId === task.id}
                            draggable="true"
                            ondragstart={(e) => handleDragStart(e, task)}
                            ondragend={handleDragEnd}
                            ondrop={(e) => handleTaskDrop(e, task)}
                            ondragover={(e) => { e.preventDefault(); handleDragOver(e, col.id); }}
                        >
                            <div class="card-root">
                                <KanbanTaskCard
                                    {task}
                                    on:toggle={(e) => dispatch('toggle', e.detail)}
                                    on:edit={(e) => dispatch('edit', e.detail)}
                                />
                                {#if childrenMap.has(task.id)}
                                    <div class="subtasks-nest">
                                        {#each childrenMap.get(task.id)! as subtask (subtask.id)}
                                            <div class="subtask-card">
                                                <KanbanTaskCard
                                                    task={subtask}
                                                    on:toggle={(e) => dispatch('toggle', e.detail)}
                                                    on:edit={(e) => dispatch('edit', e.detail)}
                                                />
                                            </div>
                                        {/each}
                                    </div>
                                {/if}
                            </div>
                        </div>
                    {/each}
                    
                    {#if dragOverSectionId === col.id && draggingTaskId}
                        <div class="drop-indicator"></div>
                    {/if}

                    {#if addingToSectionId === col.id}
                        <div class="add-task-input-wrapper">
                             <input
                                id="new-task-input-{col.id}"
                                type="text"
                                class="new-task-input"
                                placeholder="Task title"
                                onkeydown={(e) => {
                                    if (e.key === 'Enter') {
                                        const target = e.currentTarget;
                                        if (target.value.trim()) {
                                            dispatch('addTask', { sectionId: col.id === 'undefined' ? undefined : col.id, title: target.value.trim() });
                                            target.value = '';
                                            addingToSectionId = null;
                                        }
                                    } else if (e.key === 'Escape') {
                                        addingToSectionId = null;
                                    }
                                }}
                                onblur={() => addingToSectionId = null}
                             />
                        </div>
                    {:else if !draggingTaskId}
                        <button class="add-task-ghost" onclick={() => {
                            addingToSectionId = col.id;
                            setTimeout(() => document.getElementById(`new-task-input-${col.id}`)?.focus(), 0);
                        }}>
                            <span class="plus-icon">+</span> Add Task
                        </button>
                    {/if}

                    {#if col.id !== 'undefined' && !draggingTaskId}
                        <button class="add-section-inline" onclick={() => {
                            dispatch('addSection', { name: 'New Section' });
                        }} title="Add section after this one">
                            <span class="plus-icon">+</span> Add Section
                        </button>
                    {/if}
                </div>
            </div>
        {/each}
        
        <div class="column add-section-column">
             {#if isAddingSection}
                 <input 
                     id="new-global-section-input-kanban"
                     type="text"
                     class="new-task-input section-input"
                     placeholder="Section name"
                     onkeydown={(e) => {
                         if (e.key === 'Enter') {
                             const val = e.currentTarget.value.trim();
                             if (val) {
                                 dispatch('addSection', { name: val });
                                 isAddingSection = false;
                             }
                         } else if (e.key === 'Escape') {
                             isAddingSection = false;
                         }
                     }}
                     onblur={() => isAddingSection = false}
                  />
             {:else}
                 <button class="add-section-btn" onclick={() => {
                     isAddingSection = true;
                     setTimeout(() => document.getElementById('new-global-section-input-kanban')?.focus(), 0);
                 }}>
                     <span>+</span> Add Section
                 </button>
             {/if}
        </div>
    </div>
</div>

<style>
    .kanban-view {
        flex: 1;
        overflow-x: auto;
        overflow-y: hidden;
        height: 100%;
        padding: var(--spacing-md);
        background-color: var(--color-bg-base);
        /* Smooth scrolling */
        scroll-behavior: smooth;
    }
    
    .board {
        display: flex;
        height: 100%;
        gap: var(--spacing-lg);
        padding-bottom: var(--spacing-md);
    }
    
    .column {
        min-width: 290px;
        max-width: 290px;
        display: flex;
        flex-direction: column;
        height: 100%;
        border-radius: var(--border-radius-base);
        border: var(--button-border);
        background: var(--color-bg-sidebar);
        transition: background-color 0.2s ease;
    }

    :root[data-theme="retro98"] .column {
        border: var(--border-inset);
    }

    .column.drag-over {
        background-color: rgba(0, 0, 0, 0.02);
    }

    :root[data-theme="dark"] .column.drag-over {
        background-color: rgba(255, 255, 255, 0.03);
    }
    
    .column-header {
        padding: var(--spacing-sm);
        font-weight: 600;
        display: flex;
        justify-content: space-between;
        align-items: center;
        color: var(--color-text-primary);
    }

    .header-left {
        display: flex;
        align-items: center;
        gap: 8px;
    }

    .delete-column-btn {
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

    .column:hover .delete-column-btn {
        opacity: 0.6;
    }

    .delete-column-btn:hover {
        opacity: 1 !important;
        background: var(--color-bg-hover);
        transform: scale(1.1);
    }

    .column-title {
        font-size: var(--font-size-base);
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
    
    .column-content {
        flex: 1;
        min-height: 0; /* Required for overflow:auto to work in flex child */
        overflow-y: auto;
        overflow-x: hidden;
        padding: 0 var(--spacing-sm);
        padding-bottom: var(--spacing-md);
        display: flex;
        flex-direction: column;
        gap: 6px;
        /* Custom scrollbar styling */
        scrollbar-width: thin;
        scrollbar-color: var(--color-border) transparent;
    }

    .column-content::-webkit-scrollbar {
        width: 6px;
    }

    .column-content::-webkit-scrollbar-track {
        background: transparent;
    }

    .column-content::-webkit-scrollbar-thumb {
        background-color: var(--color-border);
        border-radius: 3px;
    }

    .column-content::-webkit-scrollbar-thumb:hover {
        background-color: var(--color-text-secondary);
    }

    /* Drag wrapper */
    .draggable-wrapper {
        /* Minimal wrapper - card handles all styling */
        cursor: grab;
        transition: opacity 0.2s;
    }

    .draggable-wrapper.is-dragging {
        opacity: 0.4;
    }

    .card-root {
        width: 100%;
    }

    /* Subtask nest */
    .subtasks-nest {
        margin-top: 6px;
        padding-left: 8px;
        border-left: 2px solid var(--color-border);
        display: flex;
        flex-direction: column;
        gap: 4px;
    }

    .subtask-card {
        width: 100%;
    }

    .drop-indicator {
        height: 2px;
        background-color: var(--color-primary);
        border-radius: 2px;
        margin: 4px 0;
    }
    
    .add-task-ghost {
        margin-top: 8px;
        text-align: left;
        background: transparent;
        border: 1px dashed var(--color-divider);
        color: var(--color-text-secondary);
        cursor: pointer;
        padding: 8px;
        border-radius: var(--button-radius);
        font-size: var(--font-size-sm);
        font-weight: 500;
        display: flex;
        align-items: center;
        gap: 8px;
        transition: all 0.2s;
    }
    
    :root[data-theme="retro98"] .add-task-ghost {
        border: 1px dashed black;
        border-radius: 0;
        background: transparent;
        color: black;
    }

    .plus-icon {
        color: var(--color-primary);
        font-size: var(--font-size-lg);
        font-weight: 300;
    }

    .add-task-ghost:hover {
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
    }

    .add-task-input-wrapper {
        margin-top: 8px;
    }

    .add-section-inline {
        margin-top: 8px;
        text-align: left;
        background: transparent;
        border: 1px dashed var(--color-divider);
        color: var(--color-text-secondary);
        cursor: pointer;
        padding: 8px;
        border-radius: var(--button-radius);
        font-size: var(--font-size-sm);
        font-weight: 500;
        display: flex;
        align-items: center;
        gap: 8px;
        transition: all 0.2s;
        opacity: 0.7;
    }

    .add-section-inline:hover {
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
        opacity: 1;
        border-color: var(--color-primary);
    }

    :root[data-theme="retro98"] .add-section-inline {
        border: 1px dashed black;
        border-radius: 0;
        background: transparent;
        color: black;
    }

    .new-task-input {
        width: 100%;
        padding: 3px 12px;
        border-radius: var(--button-radius);
        border: var(--button-border);
        background: var(--color-bg-hover);
        color: var(--color-text-primary);
        font-size: var(--font-size-sm);
        transition: border-color 0.2s, background-color 0.2s;
    }
    :root[data-theme="retro98"] .new-task-input {
        border: var(--border-inset);
        background: white;
        border-radius: 0;
    }
    .new-task-input:focus {
        outline: none;
        background-color: var(--color-bg-base);
    }

    .add-section-column {
        min-width: 290px;
        border: none;
    }

    .add-section-btn {
        margin-top: var(--spacing-xs);
        background: var(--color-bg-sidebar);
        border: 1px dashed var(--color-divider);
        color: var(--color-text-secondary);
        cursor: pointer;
        font-weight: 600;
        padding: 8px;
        display: flex;
        align-items: center;
        gap: 8px;
        transition: all 0.2s;
        border-radius: var(--button-radius);
    }
    .add-section-btn:hover {
        opacity: 0.8;
        background: var(--color-bg-hover);
    }
    :root[data-theme="retro98"] .add-section-btn {
        border: var(--border-outset);
        background: #c0c0c0;
        color: black;
        border-radius: 0;
    }
    :root[data-theme="retro98"] .add-section-btn:active {
        border: var(--border-inset);
    }
    .subtasks-nest {
        margin-left: 12px;
        border-left: 1px solid var(--color-divider);
        padding-left: 4px;
        display: flex;
        flex-direction: column;
        gap: 2px;
        background: rgba(0,0,0,0.02);
    }
    :root[data-theme="dark"] .subtasks-nest {
        background: rgba(255,255,255,0.02);
    }
    .subtask-card {
        transform: scale(0.98);
        transform-origin: left;
    }
</style>
