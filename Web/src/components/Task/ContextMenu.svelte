<script lang="ts">
  import { onMount } from 'svelte';
  import type { TodoItem, Project } from '../../lib/types';
  import DatePicker from './DatePicker.svelte';

  let { 
      x, 
      y, 
      task, 
      projects = [],
      onaction,
      onclose
  } = $props<{ 
      x: number, 
      y: number, 
      task: TodoItem,
      projects: Project[],
      onaction?: (detail: { action: string, value: any, task: TodoItem }) => void,
      onclose?: () => void
  }>();
  
  let menuEl: HTMLDivElement;
  let showDatePicker = $state(false);
  
  function handleClickOutside(e: MouseEvent) {
      if (showDatePicker) return; // Don't close while datepicker is open
      if (menuEl && !menuEl.contains(e.target as Node)) {
          onclose?.();
      }
  }
  
  onMount(() => {
      // Adjust position if out of bounds
      const rect = menuEl.getBoundingClientRect();
      let safeX = x;
      let safeY = y;
      
      // Add extra margin for bounds checking
      if (x + rect.width > window.innerWidth - 8) safeX = window.innerWidth - rect.width - 8;
      if (y + rect.height > window.innerHeight - 8) safeY = window.innerHeight - rect.height - 8;
      
      menuEl.style.left = `${safeX}px`;
      menuEl.style.top = `${safeY}px`;
      
      document.addEventListener('click', handleClickOutside);
      return () => document.removeEventListener('click', handleClickOutside);
  });
  
  function action(act: string, val: any = null) {
      if (act === 'toggleDatePicker') {
          showDatePicker = !showDatePicker;
          return;
      }
      onaction?.({ action: act, value: val, task });
      // Close menu after dispatching (except for toggleDatePicker which is handled above)
      if (act !== 'toggleDatePicker') {
          onclose?.();
      }
  }
</script>

<div class="context-menu" bind:this={menuEl}>
    {#if showDatePicker}
        <DatePicker 
            isOpen={showDatePicker}
            value={task.dueDate} 
            onselect={(e) => action('setCustomDate', e.detail.date)} 
            onclose={() => showDatePicker = false}
        />
        <div class="divider"></div>
        <button class="menu-item" onclick={() => showDatePicker = false}>
            <span class="icon">⬅️</span> Back
        </button>
    {:else}
        <div class="menu-item header">
        {task.title.substring(0, 30)}{task.title.length > 30 ? '...' : ''}
    </div>
    <div class="divider"></div>
    
    <button class="menu-item" onclick={() => action('edit')}>
        <span class="icon">✏️</span> Edit Task
    </button>
    
    <button class="menu-item" onclick={() => action('duplicate')}>
        <span class="icon">📑</span> Duplicate
    </button>
    
    <div class="divider"></div>
    <div class="submenu-label">Priority</div>
    <div class="priority-grid">
        <button class="p-btn p1" onclick={() => action('setPriority', 1)}>P1</button>
        <button class="p-btn p2" onclick={() => action('setPriority', 2)}>P2</button>
        <button class="p-btn p3" onclick={() => action('setPriority', 3)}>P3</button>
        <button class="p-btn p4" onclick={() => action('setPriority', 4)}>P4</button>
    </div>
    
    <div class="divider"></div>
    <div class="submenu-label">Schedule</div>
    <button class="menu-item" onclick={() => action('setDueDate', 'today')}>
        <span class="icon" style="color: var(--color-priority-1)">📅</span> Today
    </button>
    <button class="menu-item" onclick={() => action('setDueDate', 'tomorrow')}>
        <span class="icon" style="color: var(--color-priority-2)">☀️</span> Tomorrow
    </button>
    <button class="menu-item" onclick={() => action('setDueDate', 'next_week')}>
        <span class="icon" style="color: var(--color-priority-3)">🗓️</span> Next Week
    </button>
    <button class="menu-item" onclick={() => action('toggleDatePicker')}>
        <span class="icon" style="color: var(--color-primary)">📌</span> Pick Date
    </button>
    <button class="menu-item" onclick={() => action('setDueDate', null)}>
        <span class="icon" style="color: var(--color-text-secondary)">🚫</span> No Date
    </button>

    {#if projects.length > 1}
        <div class="divider"></div>
        <div class="submenu-label">Move to Project</div>
        {#each projects.filter(p => p.id !== task.projectId && p.id !== 'inbox') as project}
            <button class="menu-item" onclick={() => action('moveToProject', project.id)}>
                <span class="project-dot" style="background-color: {project.color}"></span>
                {project.name}
            </button>
        {/each}
    {/if}

    <div class="divider"></div>
    
    <button class="menu-item delete" onclick={() => action('delete')}>
        <span class="icon">🗑️</span> Delete Task
    </button>
    {/if}
</div>

<style>
    .context-menu {
        position: fixed;
        background: var(--color-bg-base);
        border: 1px solid var(--color-border);
        box-shadow: 0 4px 20px rgba(0, 0, 0, 0.1);
        border-radius: 6px; /* Squarer rounding */
        z-index: 1000;
        min-width: 220px;
        padding: 4px;
        color: var(--color-text-primary);
        font-size: var(--font-size-base);
        margin: 0;
    }
    
    .menu-item {
        display: flex;
        align-items: center;
        width: 100%;
        padding: 3px 12px;
        background: none;
        border: none;
        border-radius: 4px; /* Internal rounding */
        text-align: left;
        cursor: pointer;
        color: var(--color-text-primary);
        font-size: var(--font-size-base);
        gap: 12px;
        transition: background-color 0.15s, box-shadow 0.15s;
    }

    .icon {
        width: 16px;
        display: inline-flex;
        justify-content: center;
    }

    .menu-item:hover {
        background-color: var(--color-bg-hover);
    }
    
    .menu-item.header {
        font-weight: 500;
        color: var(--color-text-primary);
        cursor: default;
        background: none;
        font-size: var(--font-size-sm);
        padding-top: 8px;
        padding-bottom: 8px;
    }
    
    .divider {
        height: 1px;
        background: var(--color-divider);
        margin: 4px -4px; /* Stretch to edges despite padding */
    }
    
    .submenu-label {
        font-size: var(--font-size-xs);
        color: var(--color-text-secondary);
        padding: 6px 12px 4px 12px;
        font-weight: 600;
        text-transform: uppercase;
        letter-spacing: 0.5px;
    }
    
    .priority-grid {
        display: flex;
        padding: 4px 8px;
        gap: 6px;
    }
    
    .p-btn {
        flex: 1;
        border: 1px solid transparent;
        background: none;
        border-radius: 4px;
        cursor: pointer;
        font-size: var(--font-size-sm);
        font-weight: 500;
        padding: 4px 0;
        transition: background-color 0.1s;
    }

    .p-btn.p1 { color: var(--color-priority-1); }
    .p-btn.p2 { color: var(--color-priority-2); }
    .p-btn.p3 { color: var(--color-priority-3); }
    .p-btn.p4 { color: var(--color-text-secondary); }
    
    .p-btn:hover { background-color: var(--color-bg-hover); }
    
    .menu-item.delete {
        color: var(--color-priority-1);
    }
    .menu-item.delete:hover {
        background-color: rgb(from var(--color-priority-1) r g b / 0.1);
    }

    .project-dot {
        width: 10px;
        height: 10px;
        border-radius: 50%;
        flex-shrink: 0;
    }
</style>
