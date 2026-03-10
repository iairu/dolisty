<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import type { TodoItem } from '../../lib/types';

  const dispatch = createEventDispatcher();

  let { task } = $props<{ task: TodoItem }>();

  let isHovered = $state(false);

  function toggle(e: MouseEvent) {
      e.stopPropagation();
      dispatch('toggle', task);
  }
</script>

<div
    class="kanban-task-card"
    class:completed={task.isChecked}
    class:hovered={isHovered}
    onmouseenter={() => isHovered = true}
    onmouseleave={() => isHovered = false}
    onclick={() => dispatch('edit', task)}
>
    <div class="checkbox-container">
        <button class="kanban-checkbox" class:checked={task.isChecked} onclick={toggle} aria-label="Toggle task">
            {#if task.isChecked}
                <svg width="12" height="12" viewBox="0 0 24 24" class="check-icon">
                    <path fill="currentColor" d="M9 16.17L4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z"/>
                </svg>
            {/if}
        </button>
    </div>
    <span class="task-title" class:checked={task.isChecked}>{task.title}</span>
</div>

<style>
    .kanban-task-card {
        display: flex;
        align-items: flex-start;
        gap: 8px;
        padding: 10px 12px;
        background: var(--color-bg-base);
        border: 1px solid var(--color-border);
        border-radius: 8px;
        cursor: pointer;
        transition: all 0.15s ease;
        min-height: 48px;
        width: 100%;
    }

    .kanban-task-card:hover {
        background: var(--color-bg-hover);
        border-color: color-mix(in srgb, var(--color-primary) 30%, var(--color-border));
        box-shadow: 0 2px 8px rgba(0, 0, 0, 0.08);
    }

    .kanban-task-card.completed {
        opacity: 0.6;
    }

    .kanban-task-card.completed .task-title {
        text-decoration: line-through;
        color: var(--color-text-secondary);
    }

    .checkbox-container {
        flex-shrink: 0;
        padding-top: 2px;
    }

    .kanban-checkbox {
        width: 18px;
        height: 18px;
        border-radius: 4px;
        border: 2px solid var(--color-border);
        background: transparent;
        padding: 0;
        display: flex;
        align-items: center;
        justify-content: center;
        cursor: pointer;
        transition: all 0.15s ease;
        flex-shrink: 0;
    }

    .kanban-checkbox:hover {
        border-color: var(--color-primary);
        background: color-mix(in srgb, var(--color-primary) 10%, transparent);
    }

    .kanban-checkbox.checked {
        background: var(--color-primary);
        border-color: var(--color-primary);
    }

    .check-icon {
        color: white;
    }

    .task-title {
        flex: 1;
        font-size: var(--font-size-sm);
        color: var(--color-text-primary);
        line-height: 1.4;
        word-break: break-word;
        min-width: 0;
        padding-top: 1px;
    }

    .task-title.checked {
        text-decoration: line-through;
        color: var(--color-text-secondary);
    }

    :root[data-theme="retro98"] .kanban-task-card {
        border: 2px solid #000000;
        border-radius: 0;
    }

    :root[data-theme="retro98"] .kanban-checkbox {
        border: 2px solid #000000;
        border-radius: 0;
    }

    :root[data-theme="retro98"] .kanban-checkbox.checked {
        background: #000000;
    }
</style>
