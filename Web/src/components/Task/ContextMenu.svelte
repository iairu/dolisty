<script lang="ts">
  import { createEventDispatcher, onMount } from 'svelte';
  import type { TodoItem, Project } from '../../lib/types';
  
  const dispatch = createEventDispatcher();
  
  let { x, y, task, projects = [] } = $props<{ 
      x: number, 
      y: number, 
      task: TodoItem,
      projects: Project[]
  }>();
  
  let menuEl: HTMLDivElement;
  
  function handleClickOutside(e: MouseEvent) {
      if (menuEl && !menuEl.contains(e.target as Node)) {
          dispatch('close');
      }
  }
  
  onMount(() => {
      // Adjust position if out of bounds
      const rect = menuEl.getBoundingClientRect();
      let safeX = x;
      let safeY = y;
      
      if (x + rect.width > window.innerWidth) safeX = window.innerWidth - rect.width - 10;
      if (y + rect.height > window.innerHeight) safeY = window.innerHeight - rect.height - 10;
      
      menuEl.style.left = `${safeX}px`;
      menuEl.style.top = `${safeY}px`;
      
      document.addEventListener('click', handleClickOutside);
      return () => document.removeEventListener('click', handleClickOutside);
  });
  
  function action(act: string, val: any = null) {
      dispatch('action', { action: act, value: val, task });
  }
</script>

<div class="context-menu" bind:this={menuEl}>
    <div class="menu-item header">
        {task.title.substring(0, 20)}{task.title.length > 20 ? '...' : ''}
    </div>
    <div class="divider"></div>
    
    <button class="menu-item" onclick={() => action('edit')}>Edit Task</button>
    
    <div class="submenu-label">Priority</div>
    <div class="priority-grid">
        <button class="p-btn p1" onclick={() => action('setPriority', 1)}>P1</button>
        <button class="p-btn p2" onclick={() => action('setPriority', 2)}>P2</button>
        <button class="p-btn p3" onclick={() => action('setPriority', 3)}>P3</button>
        <button class="p-btn p4" onclick={() => action('setPriority', 4)}>P4</button>
    </div>
    
    <div class="submenu-label">Schedule</div>
    <button class="menu-item" onclick={() => action('setDueDate', 'today')}>
        <span>📅 Today</span>
    </button>
    <button class="menu-item" onclick={() => action('setDueDate', 'tomorrow')}>
        <span>☀️ Tomorrow</span>
    </button>
    <button class="menu-item" onclick={() => action('setDueDate', 'next_week')}>
        <span>🗓️ Next Week</span>
    </button>
    <button class="menu-item" onclick={() => action('setDueDate', null)}>
        <span>🚫 No Date</span>
    </button>
    
    <div class="divider"></div>
    
    <button class="menu-item delete" onclick={() => action('delete')}>
        <span>🗑️ Delete Task</span>
    </button>
</div>

<style>
    .context-menu {
        position: fixed;
        background: var(--color-bg-base);
        border: 1px solid var(--color-border);
        box-shadow: 0 4px 12px rgba(0,0,0,0.15);
        border-radius: 6px;
        z-index: 1000;
        min-width: 180px;
        padding: 4px 0;
        color: var(--color-text-primary);
        font-size: 13px;
    }
    
    .menu-item {
        display: flex;
        align-items: center;
        width: 100%;
        padding: 6px 12px;
        background: none;
        border: none;
        text-align: left;
        cursor: pointer;
        color: inherit;
        gap: 8px;
    }
    .menu-item:hover {
        background-color: var(--color-bg-hover);
    }
    
    .menu-item.header {
        font-weight: 600;
        color: var(--color-text-secondary);
        cursor: default;
        background: none;
        font-size: 12px;
        padding-bottom: 4px;
    }
    
    .divider {
        height: 1px;
        background: var(--color-divider);
        margin: 4px 0;
    }
    
    .submenu-label {
        font-size: 11px;
        color: var(--color-text-secondary);
        padding: 4px 12px;
        font-weight: 600;
    }
    
    .priority-grid {
        display: flex;
        padding: 0 8px;
        gap: 4px;
        margin-bottom: 4px;
    }
    
    .p-btn {
        flex: 1;
        border: 1px solid transparent;
        background: none;
        border-radius: 4px;
        cursor: pointer;
        font-size: 12px;
        padding: 2px 0;
    }
    .p-btn.p1 { color: var(--color-priority-1); border-color: var(--color-priority-1); }
    .p-btn.p2 { color: var(--color-priority-2); border-color: var(--color-priority-2); }
    .p-btn.p3 { color: var(--color-priority-3); border-color: var(--color-priority-3); }
    .p-btn.p4 { color: var(--color-text-secondary); border-color: var(--color-text-secondary); }
    
    .p-btn:hover { background-color: var(--color-bg-hover); }
    
    .menu-item.delete {
        color: var(--color-priority-1);
    }
    .menu-item.delete:hover {
        background-color: rgba(209, 69, 59, 0.1);
    }
</style>
