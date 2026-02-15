<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import type { TodoItem } from '../../lib/types';

  const dispatch = createEventDispatcher();

  let { task, projectName } = $props<{ 
      task: TodoItem, 
      projectName?: string 
  }>();
  
  // Derived state
  let priorityColor = $derived(`var(--color-priority-${task.priority})`);
  let isOverdue = $derived(task.dueDate ? new Date(task.dueDate) < new Date() : false);
  
  function toggle(e: MouseEvent) {
      e.stopPropagation();
      dispatch('toggle', task);
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events -->
<div 
    class="task-item" 
    role="button"
    tabindex="0"
    onclick={() => dispatch('edit', task)}
    oncontextmenu={(e) => { e.preventDefault(); dispatch('contextmenu', { task, x: e.clientX, y: e.clientY }); }}
>
  <button class="checkbox" 
          class:checked={task.isChecked} 
          style="--priority-color: {priorityColor}"
          onclick={toggle}
          aria-label="Toggle task completion"
  >
      {#if task.isChecked}
          <svg width="16" height="16" viewBox="0 0 24 24">
              <path fill="currentColor" d="M9 16.17L4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z"/>
          </svg>
      {/if}
  </button>
  
  <div class="content">
      <div class="title-row">
          <span class="title" class:checked={task.isChecked}>{task.title}</span>
          {#if task.isRecurring}
              <span class="recurring" title={task.recurrenceRule || 'Recurring'}>🔁</span>
          {/if}
          {#if projectName}
               <span class="project-tag">#{projectName}</span>
          {/if}
      </div>
      
      <div class="meta-row">
          {#if task.dueDate}
              <span class="date" class:overdue={isOverdue}>
                  📅 {new Date(task.dueDate).toLocaleDateString(undefined, { month: 'short', day: 'numeric', weekday: 'short' })}
              </span>
          {/if}
          {#if task.notes}
               <span class="notes-preview">{task.notes}</span>
          {/if}
      </div>
  </div>
</div>

<style>
  .task-item {
      display: flex;
      padding: 6px 12px; /* Compact padding */
      border-bottom: 1px solid var(--color-divider);
      gap: 12px;
      cursor: pointer;
      align-items: flex-start;
      transition: background-color 0.1s;
  }
  
  .task-item:hover {
      background-color: var(--color-bg-hover);
  }

  .checkbox {
      width: 18px;
      height: 18px;
      border-radius: 50%;
      border: 2px solid var(--priority-color);
      background: transparent;
      padding: 0;
      display: flex;
      align-items: center;
      justify-content: center;
      color: white;
      transition: all 0.2s;
      flex-shrink: 0;
      margin-top: 2px; /* Align with text */
      cursor: pointer;
  }

  .checkbox.checked {
      background-color: var(--priority-color);
      border-color: var(--priority-color);
  }
  
  /* Hover check effect */
  .checkbox:not(.checked):hover {
      background-color: hsla(var(--priority-color-hsl), 0.1);
  }

  .content {
      flex: 1;
      display: flex;
      flex-direction: column;
      gap: 2px;
      min-width: 0; /* Truncation */
  }
  
  .title-row {
      display: flex;
      align-items: center;
      gap: 6px;
  }

  .title {
      font-size: 14px;
      line-height: 1.4;
      color: var(--color-text-primary);
  }

  .title.checked {
      text-decoration: line-through;
      color: var(--color-text-secondary);
  }

  .meta-row {
      display: flex;
      align-items: center;
      gap: 8px;
      font-size: 12px;
      color: var(--color-text-secondary);
      min-height: 16px;
  }
  
  .notes-preview {
      white-space: nowrap;
      overflow: hidden;
      text-overflow: ellipsis;
      max-width: 200px;
      opacity: 0.8;
  }

  .date {
      color: var(--color-text-secondary);
  }
  .date.overdue {
      color: var(--color-priority-1);
  }
  
  .recurring {
      font-size: 10px;
      opacity: 0.7;
  }
  
  .project-tag {
      font-size: 10px;
      color: var(--color-text-secondary);
      background: var(--color-bg-sidebar); /* Subtle bg */
      padding: 1px 4px;
      border-radius: 4px;
      opacity: 0.8;
  }
</style>
