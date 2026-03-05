<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import type { TodoItem, Section } from '../../lib/types';
  import TaskItem from '../Task/TaskItem.svelte';

  const dispatch = createEventDispatcher();
  
  let { tasks = [], sections = [] } = $props<{ tasks: TodoItem[], sections: Section[] }>();
  
  let addingToSectionId = $state<string | null>(null);
  let isAddingSection = $state(false);

  let draggingTaskId = $state<string | null>(null);
  let dragOverSectionId = $state<string | null>(null);

  let columns = $derived.by(() => {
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
      
      return cols;
  });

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
                    <span class="column-title">{col.title}</span>
                    <span class="count">{col.tasks.length}</span>
                </div>
                
                <div class="column-content">
                    {#each col.tasks as task (task.id)}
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
                            <TaskItem 
                                {task} 
                                on:toggle={(e) => dispatch('toggle', e.detail)}
                                on:edit={(e) => dispatch('edit', e.detail)}
                                on:contextmenu={(e) => dispatch('contextmenu', e.detail)}
                            />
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
        border-radius: 4px;
        transition: background-color 0.2s ease;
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

    .column-title {
        font-size: var(--font-size-base);
    }
    
    .count {
        color: var(--color-text-secondary);
        font-size: var(--font-size-xs);
        font-weight: normal;
        background: var(--color-bg-sidebar);
        padding: 2px 8px;
        border-radius: 6px;
    }
    
    .column-content {
        flex: 1;
        min-height: 0; /* Required for overflow:auto to work in flex child */
        overflow-y: auto;
        padding: 0 var(--spacing-sm);
        padding-bottom: var(--spacing-md);
        display: flex;
        flex-direction: column;
        gap: 6px;
    }

    /* Drag wrapper */
    .draggable-wrapper {
        background: var(--color-bg-base);
        border: 1px solid var(--color-border);
        border-radius: 4px;
        box-shadow: 0 1px 3px rgba(0,0,0,0.05);
        cursor: grab;
        transition: box-shadow 0.2s, opacity 0.2s;
        /* For the task item inside to look correct */
        overflow: hidden;
    }

    .draggable-wrapper:hover {
        box-shadow: 0 4px 12px rgba(0,0,0,0.08);
    }

    .draggable-wrapper.is-dragging {
        opacity: 0.4;
        border: 1px dashed var(--color-primary);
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
        background: none;
        border: none;
        color: var(--color-text-secondary);
        cursor: pointer;
        padding: 8px;
        border-radius: 6px;
        font-size: var(--font-size-sm);
        font-weight: 500;
        display: flex;
        align-items: center;
        gap: 8px;
        transition: all 0.2s;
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

    .new-task-input {
        width: 100%;
        padding: 8px 12px;
        border-radius: 6px;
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

    .add-section-column {
        min-width: 290px;
        border: none;
    }
    
    .add-section-btn {
        margin-top: var(--spacing-xs);
        background: none;
        border: none;
        color: var(--color-text-secondary);
        cursor: pointer;
        font-weight: 600;
        padding: 8px;
        display: flex;
        align-items: center;
        gap: 8px;
        transition: color 0.2s;
    }
    .add-section-btn:hover {
        color: var(--color-primary);
    }
</style>
