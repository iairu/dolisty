<script lang="ts">
  import { createEventDispatcher, onMount } from 'svelte';
  import type { TodoItem } from '../../lib/types';
  import { sparklesService } from '../../lib/SparklesService';
  import { RecurrenceService } from '../../lib/RecurrenceService';
  import { notificationQueueService } from '../../lib/NotificationQueueService';

  const dispatch = createEventDispatcher();

  let { 
      task, 
      projectName,
      isSelected = false,
      onToggleSelect
  } = $props<{
      task: TodoItem,
      projectName?: string,
      isSelected?: boolean,
      onToggleSelect?: (taskId: string) => void
  }>();

  function getRecurrenceDisplay(): string {
      if (!task.recurrenceRule) return '';
      return RecurrenceService.getRecurrenceDescription(task.recurrenceRule);
  }

  function formatTimeDisplay(time: string): string {
      return RecurrenceService.formatTimeForDisplay(time);
  }

  // Derived state
  let priorityColor = $derived(`var(--color-priority-${task.priority})`);
  let priorityBg = $derived(`color-mix(in srgb, var(--color-priority-${task.priority}) 15%, transparent)`);
  let isOverdue = $derived(task.dueDate ? new Date(task.dueDate) < new Date() : false);
  
  // Check if task is a note (title starts with "!")
  let isNote = $derived(task.title?.startsWith('!') ?? false);
  // Get display title without the "!" prefix for notes
  let displayTitle = $derived(isNote ? task.title?.slice(1).trim() ?? task.title : task.title);

  // Sparkles effect state
  let sparklesEnabled = $state(true);
  
  // Notification queue state
  let isQueued = $state(false);

  onMount(() => {
      // Check if sparkles are enabled in localStorage
      const stored = localStorage.getItem('sparklesEnabled');
      sparklesEnabled = stored !== 'false'; // Default to true
      
      const unsubscribe = notificationQueueService.subscribe((queuedIds) => {
          isQueued = queuedIds.has(task.id);
      });
      
      return () => unsubscribe();
  });

  function triggerSparkles(e: MouseEvent) {
      if (!sparklesEnabled) return;

      // Use cursor position for sparkles center
      const cursorX = e.clientX - 15;
      const cursorY = e.clientY - 15;

      // Adjust Y position based on compact mode

      // Use the service to show sparkles - they'll persist independently
      sparklesService.show({
          x: cursorX,
          y: cursorY,
          duration: 1000
      });
  }

  function toggle(e: MouseEvent) {
      e.stopPropagation();
      // Trigger sparkles BEFORE dispatching the toggle event
      // This ensures sparkles show even if task will be hidden
      if (!task.isChecked) {
          triggerSparkles(e);
      }
      dispatch('toggle', task);
  }

  function handleDragStart(e: DragEvent) {
      const dt = e.dataTransfer;
      if (dt) {
          // Set multiple data types for better browser compatibility
          dt.setData('text/plain', task.id);
          dt.setData('application/task-id', task.id);
          dt.effectAllowed = 'move';
          dt.dropEffect = 'move';
          
          // Create custom drag image
          const dragEl = e.currentTarget as HTMLElement;
          const rect = dragEl.getBoundingClientRect();
          const canvas = document.createElement('canvas');
          canvas.width = Math.min(rect.width, 300);
          canvas.height = rect.height;
          const ctx = canvas.getContext('2d');
          if (ctx) {
              // Match task item background
              ctx.fillStyle = getComputedStyle(dragEl).backgroundColor;
              ctx.fillRect(0, 0, canvas.width, canvas.height);
              // Add task title text
              ctx.fillStyle = getComputedStyle(dragEl).color;
              ctx.font = '13px -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif';
              const title = task.title.length > 40 ? task.title.substring(0, 40) + '...' : task.title;
              ctx.fillText(title, 10, 20);
          }
          dt.setDragImage(canvas, 10, 10);
      }
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events -->
<div
    class="task-item"
    class:completed={task.isChecked}
    class:selected={isSelected}
    class:is-note={isNote}
    role="button"
    tabindex="0"
    draggable={!isSelected}
    onclick={(e) => {
        if (e.shiftKey && onToggleSelect) {
            e.stopPropagation();
            onToggleSelect(task.id);
        } else {
            dispatch('edit', task);
        }
    }}
    oncontextmenu={(e) => { e.preventDefault(); dispatch('contextmenu', { task, x: e.clientX, y: e.clientY }); }}
    ondragstart={handleDragStart}
>
  <button class="drag-handle" aria-label="Drag task">
      <svg width="24" height="24" viewBox="0 0 24 24" fill="none" class="drag-icon">
          <path d="M10 8c0-1.1.9-2 2-2s2 .9 2 2-.9 2-2 2-2-.9-2-2zm0 8c0-1.1.9-2 2-2s2 .9 2 2-.9 2-2 2-2-.9-2-2z" fill="currentColor"/>
      </svg>
  </button>

  {#if onToggleSelect}
      <div class="select-wrapper">
          <button
              class="select-checkbox"
              class:checked={isSelected}
              onclick={(e) => {
                  e.stopPropagation();
                  onToggleSelect(task.id);
              }}
              aria-label="Select task"
          >
              {#if isSelected}
                  <svg width="12" height="12" viewBox="0 0 24 24" class="check-icon">
                      <path fill="currentColor" d="M9 16.17L4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z"/>
                  </svg>
              {/if}
          </button>
      </div>
  {/if}

  {#if !isNote}
  <div class="checkbox-wrapper">
      <button class="checkbox"
              class:checked={task.isChecked}
              style="--priority-color: {priorityColor}; --priority-bg: {priorityBg}"
              onclick={toggle}
              aria-label="Toggle task completion"
      >
          <div class="checkbox-inner">
              <svg width="12" height="12" viewBox="0 0 24 24" class="check-icon">
                  <path fill="currentColor" d="M9 16.17L4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z"/>
              </svg>
          </div>
      </button>
  </div>
  {/if}

  <div class="content">
      <div class="title-row">
          {#if isNote}
              <span class="note-icon">📝</span>
          {/if}
          <span class="title" class:checked={task.isChecked}>{displayTitle}</span>
          {#if task.isRecurring}
              <span class="recurring" title={getRecurrenceDisplay()}>🔁 {getRecurrenceDisplay()}</span>
          {/if}
          {#if projectName}
               <button 
                  class="project-tag" 
                  onclick={(e) => { 
                      e.stopPropagation(); 
                      window.dispatchEvent(new CustomEvent('navigateProject', { detail: task.projectId })); 
                  }}>#{projectName}</button>
          {/if}
          {#if task.tags && task.tags.length > 0}
              <div class="tags-container">
                  {#each task.tags as tag}
                      <button class="tag" onclick={(e) => {
                          e.stopPropagation();
                          window.dispatchEvent(new CustomEvent('navigateTag', { detail: tag }));
                      }}>@{tag}</button>
                  {/each}
              </div>
          {/if}
      </div>
      
      <div class="meta-row">
          {#if task.dueDate}
              <span class="date" class:overdue={isOverdue}>
                  📅 {new Date(task.dueDate).toLocaleDateString(undefined, { month: 'short', day: 'numeric'})}
              </span>
          {/if}
          {#if task.dueTime}
              <span class="time" title={isQueued ? 'Notification scheduled' : ''}>
                  🕐 {formatTimeDisplay(task.dueTime)}
                  {#if isQueued}
                    <span class="queued-indicator">🔔</span>
                  {/if}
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
      width: 100%;
      padding: var(--spacing-sm) 0;
      border-bottom: 1px solid var(--color-divider);
      gap: 0;
      cursor: pointer;
      align-items: flex-start;
      transition: background-color 0.15s ease;
      position: relative;
      box-sizing: border-box;
  }
  
  .task-item:hover {
      background-color: var(--color-bg-hover);
  }

  :root[data-theme="retro98"] .task-item:hover {
      border-bottom: 1px dotted #808080 !important;
      background-color: transparent;
  }

  .drag-handle {
      width: 24px;
      height: 24px;
      display: flex;
      align-items: center;
      justify-content: center;
      color: var(--color-text-secondary);
      opacity: 0;
      transition: opacity 0.2s ease;
      background: transparent;
      border: none;
      padding: 0;
      margin-top: -2px;
      cursor: grab;
      flex-shrink: 0;
  }

  .task-item:hover .drag-handle {
      opacity: 1;
  }

  .select-wrapper {
      display: flex;
      align-items: center;
      margin-right: var(--spacing-sm);
  }

  .select-checkbox {
      width: 20px;
      height: 20px;
      border-radius: var(--button-radius);
      border: 2px solid var(--color-border);
      background: var(--color-bg-base);
      padding: 0;
      display: flex;
      align-items: center;
      justify-content: center;
      color: var(--color-primary);
      transition: all 0.15s ease;
      flex-shrink: 0;
      cursor: pointer;
  }

  .select-checkbox:hover {
      border-color: var(--color-primary);
      background: color-mix(in srgb, var(--color-primary) 10%, transparent);
  }

  .select-checkbox.checked {
      background: var(--color-primary);
      border-color: var(--color-primary);
  }

  .task-item.selected {
      background-color: color-mix(in srgb, var(--color-primary) 8%, transparent);
      border-left: 3px solid var(--color-primary);
      padding-left: 9px;
  }

  .checkbox {
      width: 20px;
      height: 20px;
      border-radius: var(--button-radius);
      border: 1.5px solid var(--priority-color);
      background: var(--priority-bg);
      padding: 0;
      display: flex;
      align-items: center;
      justify-content: center;
      color: white;
      transition: all 0.2s cubic-bezier(0.4, 0, 0.2, 1);
      flex-shrink: 0;
      margin-top: 1px;
      margin-right: var(--spacing-sm);
      cursor: pointer;
      position: relative;
  }

  :root[data-theme="retro98"] .checkbox {
      border: 2px inset #ffffff;
      background: color-mix(in srgb, var(--priority-color) 15%, white);
      border-radius: 0;
      width: 18px;
      height: 18px;
  }
  
  :root[data-theme="retro98"] .checkbox.checked {
      background: var(--priority-color);
      border-style: inset;
  }
  
  :root[data-theme="retro98"] .checkbox.checked .check-icon {
      color: white;
  }
  
  /* Win98 priority colors on checkbox border */
  :root[data-theme="retro98"] .checkbox:not(.checked) {
      border-left-color: var(--priority-color);
      border-top-color: var(--priority-color);
  }

  .checkbox-inner {
      width: 100%;
      height: 100%;
      border-radius: var(--button-radius);
      background-color: transparent;
      display: flex;
      align-items: center;
      justify-content: center;
      transition: background-color 0.2s ease;
  }

  .checkbox:not(.checked):hover .checkbox-inner {
      background-color: var(--priority-bg);
  }

  .checkbox.checked {
      background-color: var(--priority-color);
      border-color: var(--priority-color);
      animation: checkboxCheck 0.3s cubic-bezier(0.68, -0.55, 0.265, 1.55);
  }

  .check-icon {
      opacity: 0;
      transform: scale(0.5);
      transition: all 0.2s cubic-bezier(0.4, 0, 0.2, 1);
  }

  .checkbox:not(.checked):hover .check-icon {
      opacity: 1;
      color: var(--priority-color);
      transform: scale(1);
  }

  .checkbox.checked .check-icon {
      opacity: 1;
      color: white;
      transform: scale(1);
      animation: checkmarkPop 0.3s cubic-bezier(0.68, -0.55, 0.265, 1.55) 0.1s both;
  }
  
  /* Classic 2012 theme - blue checkmarks to match Facebook 2012 style */
  :root[data-theme="classic2012"] .checkbox.checked .check-icon {
      color: #3b5998;
  }
  
  .content {
      flex: 1;
      display: flex;
      flex-direction: column;
      gap: 2px;
      min-width: 0;
      padding-right: var(--spacing-md);
  }

  .title-row {
      display: flex;
      align-items: center;
      gap: 8px;
      flex-wrap: wrap;
      min-width: 0;
  }

  .title {
      font-size: var(--font-size-base);
      color: var(--color-text-primary);
      transition: color 0.2s ease;
      flex-shrink: 1;
      min-width: 100px;
  }

  .title.checked {
      text-decoration: line-through;
      color: var(--color-text-secondary);
  }
  
  /* Win98 completed task visibility */
  :root[data-theme="retro98"] .title.checked {
      text-decoration: line-through;
      color: #404040;
      opacity: 0.7;
  }

  .tags-container {
      display: flex;
      gap: 4px;
      align-items: center;
      flex-wrap: wrap;
      flex-shrink: 0;
  }

  .tag {
      background: transparent;
      border: 1px solid var(--color-border);
      border-radius: var(--radius-sm);
      padding: 0 6px;
      font-size: 10px;
      color: var(--color-priority-2);
      font-family: var(--font-family-mono);
      background: color-mix(in srgb, var(--color-priority-2) 10%, transparent);
      cursor: pointer;
      transition: all 0.15s ease;
      white-space: nowrap;
  }

  .tag:hover {
      background: color-mix(in srgb, var(--color-priority-2) 20%, transparent);
      border-color: var(--color-priority-2);
      transform: translateY(-1px);
  }

  .tag:active {
      transform: translateY(0);
  }

  .meta-row {
      display: flex;
      align-items: center;
      gap: 12px;
      font-size: var(--font-size-sm);
      color: var(--color-text-secondary);
      min-height: 18px;
      flex-wrap: wrap;
  }

  .notes-preview {
      white-space: nowrap;
      overflow: hidden;
      text-overflow: ellipsis;
      max-width: 250px;
      flex-shrink: 1;
  }

  .date {
      color: var(--color-text-secondary);
      display: flex;
      align-items: center;
      gap: 4px;
  }
  .date.overdue {
      color: var(--color-priority-1);
      font-weight: 500;
  }

  .time {
      color: var(--color-text-secondary);
      display: flex;
      align-items: center;
      gap: 4px;
      font-size: var(--font-size-sm);
  }

  .recurring {
      font-size: 11px;
      opacity: 0.8;
      background: color-mix(in srgb, var(--color-priority-3) 10%, transparent);
      color: var(--color-priority-3);
      padding: 1px 6px;
      border-radius: 10px;
      border: 1px solid color-mix(in srgb, var(--color-priority-3) 20%, transparent);
      white-space: nowrap;
      flex-shrink: 0;
  }

  .project-tag {
      font-size: var(--font-size-xs);
      color: var(--button-text);
      background: var(--button-bg);
      border: var(--button-border);
      padding: 2px 6px;
      border-radius: var(--button-radius);
      cursor: pointer;
      white-space: nowrap;
      flex-shrink: 0;
  }
  .project-tag:hover {
      background: var(--color-border);
  }
  
  /* ── Compact Mode ───────────────────────────────────────────────────────── */
  :root[data-compact="true"] .task-item {
    padding: var(--spacing-xs) 0;
    align-items: center;
  }

  :root[data-compact="true"] .task-item .content {
    gap: 0;
    flex-direction: row;
    align-items: center;
    flex-wrap: wrap;
  }

  :root[data-compact="true"] .task-item .title-row {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    align-items: center;
    flex: 1 1 auto;
    min-width: 0;
  }

  :root[data-compact="true"] .task-item .title {
    font-size: var(--font-size-sm);
    white-space: normal;
    overflow: visible;
    text-overflow: clip;
    flex-shrink: 1;
    min-width: 100px;
  }

  :root[data-compact="true"] .task-item .meta-row {
    display: inline-flex;
    gap: 8px;
    margin-left: 8px;
    min-height: auto;
    align-items: center;
    flex-wrap: wrap;
    flex-shrink: 0;
  }

  :root[data-compact="true"] .task-item .meta-row .date,
  :root[data-compact="true"] .task-item .meta-row .notes-preview {
    font-size: 10px;
    color: var(--color-text-secondary);
    white-space: nowrap;
  }
  
  :root[data-compact="true"] .task-item .checkbox {
    width: 16px;
    height: 16px;
    margin-top: 0;
  }
  
  :root[data-compact="true"] .task-item .drag-handle {
    width: 20px;
  }
  
  :root[data-compact="true"] .task-item .recurring {
    font-size: 9px;
    padding: 0 3px;
  }
  
  :root[data-compact="true"] .task-item .tag {
    font-size: 9px;
    padding: 0 2px;
  }
  
  :root[data-compact="true"] .task-item .project-tag {
    font-size: 9px;
    padding: 1px 4px;
  }

  /* ── Responsive: Small Screens ─────────────────────────────────────────── */
  @media (max-width: 480px) {
      .task-item {
          padding: var(--spacing-sm) 4px;
      }

      .content {
          padding-right: var(--spacing-sm);
      }

      .title-row {
          gap: 6px;
      }

      .title {
          min-width: 80px;
          flex-basis: 100%;
      }

      .meta-row {
          gap: 8px;
          width: 100%;
          flex-basis: auto;
      }

      .recurring {
          font-size: 10px;
          padding: 1px 4px;
      }

      .project-tag {
          font-size: 10px;
          padding: 1px 4px;
      }

      .tag {
          font-size: 9px;
          padding: 0 3px;
      }

      :root[data-compact="true"] .task-item .title {
          min-width: 80px;
          flex-basis: 100%;
      }

      :root[data-compact="true"] .task-item .meta-row {
          margin-left: 0;
          width: 100%;
      }
  }
  
  /* ── Animations ─────────────────────────────────────────────────────────── */
  @keyframes checkboxCheck {
    0% {
      transform: scale(1);
    }
    50% {
      transform: scale(0.9);
    }
    100% {
      transform: scale(1);
    }
  }
  
  @keyframes checkmarkPop {
    0% {
      transform: scale(0.5);
      opacity: 0;
    }
    50% {
      transform: scale(1.2);
    }
    100% {
      transform: scale(1);
      opacity: 1;
    }
  }
  
  @keyframes taskComplete {
    0% {
      transform: translateX(0);
    }
    50% {
      transform: translateX(5px);
    }
    100% {
      transform: translateX(0);
    }
  }
  
  .task-item.completed {
    animation: taskComplete 0.3s ease-out;
  }

  /* Note-style tasks (title starts with "!") */
  .task-item.is-note {
      background: var(--color-bg-sidebar);
      border-left: 3px solid var(--color-priority-3);
  }

  .task-item.is-note:hover {
      background: color-mix(in srgb, var(--color-bg-sidebar) 80%, var(--color-bg-hover));
  }

  .note-icon {
      font-size: 16px;
      flex-shrink: 0;
      margin-right: 4px;
  }

  .task-item.is-note .title {
      font-style: italic;
      color: var(--color-text-secondary);
  }

  @keyframes priorityPulse {
    0%, 100% {
      box-shadow: 0 0 0 0 rgba(209, 69, 59, 0.4);
    }
    50% {
      box-shadow: 0 0 0 4px rgba(209, 69, 59, 0);
    }
  }
  
  @keyframes taskComplete {
    0% {
      transform: translateX(0);
    }
    50% {
      transform: translateX(5px);
    }
    100% {
      transform: translateX(0);
    }
  }
  
  :root:not([data-no-animations="true"]) .task-item.completed {
    animation: taskComplete 0.3s ease-out;
  }
  
  :root:not([data-no-animations="true"]) .checkbox.checked {
    animation: checkboxCheck 0.3s cubic-bezier(0.68, -0.55, 0.265, 1.55);
  }
  
  :root:not([data-no-animations="true"]) .checkbox.checked .check-icon {
    animation: checkmarkPop 0.3s cubic-bezier(0.68, -0.55, 0.265, 1.55) 0.1s both;
  }
</style>
