<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import type { TodoItem } from '../../lib/types';

  export let task: TodoItem;
  export let projectName: string | undefined = undefined; // Optional project name context
  
  const dispatch = createEventDispatcher();
  
  function toggle() {
      dispatch('toggle', task);
  }
  
  $: priorityColor = `var(--color-priority-${task.priority})`;
</script>

<div 
    class="task-item" 
    on:click={() => dispatch('edit', task)}
    on:contextmenu|preventDefault={(e) => dispatch('contextmenu', { task, x: e.clientX, y: e.clientY })}
>
  <button class="checkbox" 
          class:checked={task.isChecked} 
          style="--priority-color: {priorityColor}"
          on:click|stopPropagation={toggle}>
      {#if task.isChecked}
          <svg width="24" height="24" viewBox="0 0 24 24">
              <path fill="currentColor" d="M9 16.17L4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z"/>
          </svg>
      {/if}
  </button>
  
  <div class="content">
      <div class="title" class:checked={task.isChecked}>{task.title}</div>
      {#if task.notes}
          <div class="notes">{task.notes}</div>
      {/if}
      <div class="meta">
          {#if projectName}
              <span class="project-tag">#{projectName}</span>
          {/if}
          {#if task.dueDate}
              <span class="date" class:overdue={new Date(task.dueDate) < new Date()}>
                  📅 {new Date(task.dueDate).toLocaleDateString()}
              </span>
          {/if}
          {#if task.isRecurring}
              <span class="recurring">🔁</span>
          {/if}
      </div>
  </div>
</div>

<style>
  .task-item {
      display: flex;
      padding: var(--spacing-sm) 0;
      border-bottom: 1px solid var(--color-divider);
      gap: var(--spacing-sm);
      cursor: pointer;
  }
  
  .task-item:hover {
      background-color: var(--color-bg-hover);
  }

  .checkbox {
      width: 24px;
      height: 24px;
      border-radius: 50%;
      border: 2px solid var(--priority-color);
      background: transparent;
      padding: 0;
      display: flex;
      align-items: center;
      justify-content: center;
      color: white;
      transition: background-color 0.2s, border-color 0.2s;
  }

  .checkbox.checked {
      background-color: var(--priority-color);
      border-color: var(--priority-color);
      color: white;
  }
  
  /* Hover effect for unchecked */
  .checkbox:not(.checked):hover::after {
      content: '✓';
      color: var(--priority-color);
      opacity: 0.5;
  }

  .content {
      flex: 1;
      display: flex;
      flex-direction: column;
      gap: 2px;
  }

  .title {
      font-size: var(--font-size-base);
      line-height: 1.5;
  }

  .title.checked {
      text-decoration: line-through;
      color: var(--color-text-secondary);
  }

  .notes {
      font-size: 12px;
      color: var(--color-text-secondary);
  }

  .meta {
      display: flex;
      gap: var(--spacing-md);
      font-size: var(--font-size-sm);
      align-items: center;
  }

  .date {
      color: var(--color-text-secondary);
  }
  
  .date.overdue {
      color: var(--color-priority-1); /* Red */
  }
  
  .recurring {
      font-size: var(--font-size-xs);
      color: var(--color-text-secondary);
  }
  
  .project-tag {
      font-size: var(--font-size-xs);
      color: var(--color-text-secondary);
      background: var(--color-bg-sidebar);
      padding: 2px 4px;
      border-radius: 4px;
  }
</style>
